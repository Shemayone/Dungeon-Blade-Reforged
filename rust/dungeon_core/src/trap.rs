//! Traps: what the builders left for whoever came after the mourners.
//!
//! A trap is found with Detection (a search, or a glance in passing at
//! -2), avoided once sprung with Dodge unless it names another skill,
//! and disarmed with Crafting at the difficulty of finding it, in ten
//! turns. Failing to disarm by three or more springs it. Falls and
//! falling stone ignore armour; blades and missiles do not.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{EquipSlot, ItemKind, OpenState, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::schedule::TURN;
use crate::world::{Event, World};
use crate::wound::Location;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TrapKind {
    Pit,
    SpikedPit,
    LiddedPit,
    Blade,
    Spears,
    Block,
    Darts,
    /// Set in the head of a coffin or the frame of a door: looses when
    /// it is opened.
    Crossbow,
    ChokingGas,
    SleepingGas,
    PanicGas,
    Slab,
    /// A seal with a word on it. Found with Lore, not Detection.
    Ward,
    /// A stone that shuts the room's doors and lets the water in.
    Water,
    /// A blade that swings over one tile by the clock (`engines.rs`).
    Pendulum,
    /// A plate that lets a great round stone go down the passage.
    RollingStone,
    /// A plate that has arrows sent down the whole line.
    Volley,
    /// Fire out of the floor, by the clock.
    GraveFire,
    /// Floor over a chasm that bears one step.
    Cracked,
    /// A plate that lets oil out over the floor, and a flint on an arm to
    /// light it a few turns after.
    OilFlint,
}

impl TrapKind {
    pub const ALL: [TrapKind; 20] = [
        Self::Pit,
        Self::SpikedPit,
        Self::LiddedPit,
        Self::Blade,
        Self::Spears,
        Self::Block,
        Self::Darts,
        Self::Crossbow,
        Self::ChokingGas,
        Self::SleepingGas,
        Self::PanicGas,
        Self::Slab,
        Self::Ward,
        Self::Water,
        Self::Pendulum,
        Self::RollingStone,
        Self::Volley,
        Self::GraveFire,
        Self::Cracked,
        Self::OilFlint,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Pit => "pit",
            Self::SpikedPit => "pit of spears",
            Self::LiddedPit => "pit with a closing lid",
            Self::Blade => "scything blade",
            Self::Spears => "floor spears",
            Self::Block => "falling block",
            Self::Darts => "dart wall",
            Self::Crossbow => "crossbow niche",
            Self::ChokingGas => "choking gas",
            Self::SleepingGas => "sleeping gas",
            Self::PanicGas => "panic gas",
            Self::Slab => "falling slab",
            Self::Ward => "warded seal",
            Self::Water => "rising water",
            Self::Pendulum => "swinging blade",
            Self::RollingStone => "rolling stone",
            Self::Volley => "arrow volley",
            Self::GraveFire => "grave fire",
            Self::Cracked => "cracked floor",
            Self::OilFlint => "flint and oil trap",
        }
    }

    /// What gives it away, to one who has found it.
    pub fn tell(self) -> &'static str {
        match self {
            Self::Pit => {
                "A seam runs round four flagstones here, and they sit a hair lower than the rest. A pit."
            }
            Self::SpikedPit => {
                "These four flagstones are not stone. They are boards with clay and grit laid over them, and through the seam comes a smell of old iron. Under the cover stand spears, points up."
            }
            Self::LiddedPit => {
                "A seam round four flagstones, and a pivot rod let into the wall beside them. A pit whose lid swings shut again."
            }
            Self::Blade => {
                "A slot at waist height in both walls, scored bright at the edges. A blade swings across here, and swings back."
            }
            Self::Spears => "A row of holes in the floor, each the width of a spear shaft.",
            Self::Block => {
                "One stone of the roof is a different colour and has no mortar round it. It is meant to come down."
            }
            Self::Darts => "A row of small holes in the wall at chest height, and a flagstone that gives underfoot.",
            Self::Crossbow => {
                "A cord runs from under the lid into a hole. Something is strung to loose when this opens."
            }
            Self::ChokingGas | Self::SleepingGas | Self::PanicGas => {
                "A clay vessel is mortared in under a loose flagstone, where a foot would crack it."
            }
            Self::Slab => "A groove in the lintel, and a slab hanging in it, held by a pin.",
            Self::Ward => {
                "A word is cut into the seal and filled with something dark. Breaking it will be answered."
            }
            Self::Water => {
                "One flagstone stands a finger proud of the rest, and the foot of every wall is pierced with holes the width of a thumb, stained green below. Tread here and the room shuts and fills."
            }
            Self::Pendulum => {
                "A blade as long as a man hangs from a slot in the roof and swings across the passage, one stroke in three turns. It has worn a groove in the floor."
            }
            Self::RollingStone => {
                "One flagstone sits on a lip of air, and the floor along the passage is worn hollow down the middle, as if something round had been tried there. This plate lets it go."
            }
            Self::Volley => {
                "One flagstone sits on a lip of air. At the end of the line, in the wall, there is a stone face with its mouth open."
            }
            Self::GraveFire => {
                "Three flagstones are drilled through like a sieve and burnt black round the holes. Blue fire stands up out of them, goes down, and is a while coming back."
            }
            Self::Cracked => {
                "This stone is cracked across and has nothing under it. It will bear one step, and it will not bear standing on."
            }
            Self::OilFlint => {
                "One flagstone sits on a lip of air, and the floor round it is cut with shallow runnels, black and greasy. They lead from holes at the foot of the wall. High up there is an iron arm with a flint in its jaw."
            }
        }
    }

    /// The tiers of district it is built in.
    pub fn tiers(self) -> (u8, u8) {
        match self {
            Self::Pit | Self::Crossbow => (1, 3),
            Self::Darts => (1, 4),
            Self::SpikedPit | Self::Blade | Self::ChokingGas | Self::Ward => (2, 5),
            Self::Spears => (2, 4),
            Self::LiddedPit | Self::Block | Self::SleepingGas | Self::PanicGas | Self::Slab => {
                (3, 5)
            }
            Self::Water => (4, 5),
            Self::Pendulum | Self::RollingStone | Self::Volley | Self::Cracked => (2, 5),
            Self::OilFlint => (1, 5),
            Self::GraveFire => (3, 5),
        }
    }

    /// The skill and difficulty of getting out of its way.
    pub fn avoid(self) -> (Skill, Difficulty) {
        match self {
            Self::Pit
            | Self::SpikedPit
            | Self::Spears
            | Self::Darts
            | Self::Volley
            | Self::GraveFire
            | Self::Cracked
            | Self::OilFlint => (Skill::Dodge, Difficulty::Standard),
            Self::LiddedPit
            | Self::Blade
            | Self::Block
            | Self::Crossbow
            | Self::Slab
            | Self::Pendulum
            | Self::RollingStone => (Skill::Dodge, Difficulty::Hard),
            Self::ChokingGas => (Skill::Brawn, Difficulty::Standard),
            Self::SleepingGas => (Skill::Brawn, Difficulty::Hard),
            Self::PanicGas => (Skill::Guts, Difficulty::Hard),
            Self::Ward => (Skill::Guts, Difficulty::Hard),
            // Nothing gets out of the way of a room.
            Self::Water => (Skill::Dodge, Difficulty::Heroic),
        }
    }

    pub fn loudness(self) -> i32 {
        match self {
            Self::Pit | Self::SpikedPit => 6,
            Self::LiddedPit => 7,
            Self::Blade | Self::Spears => 5,
            Self::Block | Self::Slab => 9,
            Self::Darts | Self::Crossbow => 3,
            Self::ChokingGas | Self::SleepingGas | Self::PanicGas => 1,
            Self::Ward => 0,
            Self::Water => 4,
            Self::Pendulum | Self::GraveFire => 0,
            Self::RollingStone => 7,
            Self::Volley | Self::Cracked | Self::OilFlint => 3,
        }
    }

    pub fn is_pit(self) -> bool {
        matches!(self, Self::Pit | Self::SpikedPit | Self::LiddedPit)
    }

    pub fn is_gas(self) -> bool {
        matches!(self, Self::ChokingGas | Self::SleepingGas | Self::PanicGas)
    }

    /// Built into something that opens or breaks, not into the floor.
    pub fn is_attached(self) -> bool {
        matches!(self, Self::Crossbow | Self::Ward)
    }

    fn sound(self) -> Sound {
        match self {
            k if k.is_pit() => Sound::PitOpen,
            Self::Blade | Self::Spears | Self::Pendulum => Sound::BladeTrap,
            Self::Darts | Self::Crossbow | Self::Volley => Sound::DartTrap,
            k if k.is_gas() => Sound::GasHiss,
            Self::Ward => Sound::CurseToll,
            Self::Water | Self::OilFlint => Sound::TrapSpring,
            Self::GraveFire => Sound::FlameLit,
            _ => Sound::RubbleFall,
        }
    }
}

/// How hard a hidden thing is to find, and a found trap to disarm, by
/// the tier of the district.
pub fn tier_difficulty(tier: u8) -> Difficulty {
    match tier {
        0..=2 => Difficulty::Standard,
        3 => Difficulty::Hard,
        4 => Difficulty::Severe,
        _ => Difficulty::Heroic,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Trap {
    pub kind: TrapKind,
    pub pos: GridPos,
    pub tier: u8,
    /// The looter knows it is there.
    pub found: bool,
    /// It has gone off. A blade swings back and is never spent.
    pub sprung: bool,
    pub disarmed: bool,
    /// The passive Detection roll against it has been made.
    pub glanced: bool,
    /// The lid or seal it is built into.
    pub on: Option<StructureId>,
    /// A pit's lid has swung shut over whoever is in it.
    pub lid_shut: bool,
    /// Made safe and set again by the looter: it goes off under the
    /// next creature to cross it, and not under them.
    pub reset: bool,
}

impl Trap {
    pub fn is_armed(&self) -> bool {
        !self.disarmed && !self.sprung
    }

    /// An open hole in the floor.
    pub fn is_open_pit(&self) -> bool {
        self.kind.is_pit() && self.sprung
    }
}

/// Gas hanging in the air: three tiles wide, for twenty turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cloud {
    pub kind: TrapKind,
    pub pos: GridPos,
    /// The turn it thins out.
    pub until: u64,
    /// It has had its one try at the looter (sleep and panic).
    pub spent: bool,
}

pub const CLOUD_TURNS: u64 = 20;
pub const SLEEP_TURNS: u64 = 30;
pub const DISARM_TURNS: u32 = 10;
pub const PIT_CLIMB_TURNS: u32 = 5;
pub const PICK_TURNS: u32 = 5;

impl World {
    // ---- placing -------------------------------------------------------

    /// Sets a trap in the floor of a cell.
    pub fn add_trap(&mut self, kind: TrapKind, pos: GridPos, tier: u8) -> usize {
        self.traps.push(Trap {
            kind,
            pos,
            tier: tier.clamp(1, 5),
            found: false,
            sprung: false,
            disarmed: false,
            glanced: false,
            on: None,
            lid_shut: false,
            reset: false,
        });
        self.traps.len() - 1
    }

    /// Builds a trap into a lid, a door or a seal.
    pub fn attach_trap(&mut self, kind: TrapKind, on: StructureId, tier: u8) -> usize {
        let pos = self.structure(on).pos;
        let id = self.add_trap(kind, pos, tier);
        self.traps[id].on = Some(on);
        id
    }

    pub fn traps(&self) -> &[Trap] {
        &self.traps
    }

    pub fn clouds(&self) -> &[Cloud] {
        &self.clouds
    }

    /// The pit the looter is down, if any.
    pub fn in_pit(&self) -> bool {
        self.in_pit.is_some()
    }

    /// Traps on a cell the looter knows of.
    pub fn found_traps_at(&self, pos: GridPos) -> Vec<usize> {
        (0..self.traps.len())
            .filter(|i| self.traps[*i].pos == pos && self.traps[*i].found)
            .collect()
    }

    /// The trap in the floor of a cell, sprung or not.
    fn floor_trap_at(&self, pos: GridPos) -> Option<usize> {
        (0..self.traps.len()).find(|i| {
            let t = &self.traps[*i];
            t.pos == pos && !t.kind.is_attached() && !t.disarmed
        })
    }

    /// Nose for it: a gas trap not yet found, where the looter is about
    /// to step, is smelled and found. Returns whether it was.
    pub(crate) fn smell_gas(&mut self, pos: GridPos, dir: Dir8, events: &mut Vec<Event>) -> bool {
        let Some(id) = self.floor_trap_at(pos) else {
            return false;
        };
        let t = &self.traps[id];
        if t.found || !t.is_armed() || !t.kind.is_gas() || !self.perk(crate::perk::Perk::NoseForIt)
        {
            return false;
        }
        self.traps[id].found = true;
        events.push(Event::Message(
            crate::perk::words().say("nose_for_it", &[("side", dir.name())]),
        ));
        true
    }

    /// A step onto a cell the looter knows is trapped is refused unless
    /// they are picking their way (sneaking).
    pub(crate) fn known_trap_ahead(&self, pos: GridPos) -> Option<&'static str> {
        let t = &self.traps[self.floor_trap_at(pos)?];
        (t.found && t.is_armed() && !t.kind.is_open_work()).then_some(t.kind.name())
    }

    // ---- finding -------------------------------------------------------

    fn find_modifiers(&self) -> Vec<Modifier> {
        let mut out = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            out.push(Modifier::new("wounds", -hurt));
        }
        out.extend(self.sight_modifier());
        out
    }

    pub(crate) fn reveal_trap(&mut self, id: usize, events: &mut Vec<Event>) {
        self.traps[id].found = true;
        let tell = if self.under_plinth(id) {
            "A seam a hair wide runs round the top of the plinth. The top is a plate, and it is sitting on something that weighs what it holds."
        } else {
            self.traps[id].kind.tell()
        };
        events.push(Event::Message(tell.to_string()));
    }

    /// One glance in passing at each hidden trap that comes within two
    /// tiles: Detection at -2. A spear, shovel or pole held out in front
    /// at a sneaking pace adds 2 against what is in the floor.
    pub(crate) fn glance_for_traps(&mut self, probing: bool, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let near: Vec<usize> = (0..self.traps.len())
            .filter(|i| {
                let t = &self.traps[*i];
                !t.found
                    && !t.glanced
                    && !t.disarmed
                    && t.kind != TrapKind::Ward
                    && t.pos.level == here.level
                    && t.pos.distance(here) <= crate::explore::GLANCE_RADIUS
                    && self.is_visible(t.pos)
            })
            .collect();
        for id in near {
            self.traps[id].glanced = true;
            let character = self.player().character.clone();
            let mut modifiers = self.find_modifiers();
            if !character.has(crate::perk::Perk::EyeForStone) {
                modifiers.push(Modifier::new("in passing", -2));
            }
            if probing && !self.traps[id].kind.is_attached() {
                modifiers.push(Modifier::new("probing ahead", 2));
            }
            let told = self.tell_bonus(self.traps[id].kind);
            if told != 0 {
                modifiers.push(Modifier::new("told what to look for", told));
            }
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Detection,
                tier_difficulty(self.traps[id].tier),
                modifiers,
            );
            if result.success {
                events.push(Event::Check(result));
                self.reveal_trap(id, events);
            }
        }
    }

    /// A search's one roll set against each hidden trap in the eight
    /// tiles around, by its tier. Wards answer to Lore at Hard instead.
    pub(crate) fn search_for_traps(
        &mut self,
        total: i32,
        critical: bool,
        events: &mut Vec<Event>,
    ) -> u32 {
        let here = self.player().pos;
        let near: Vec<usize> = (0..self.traps.len())
            .filter(|i| {
                let t = &self.traps[*i];
                !t.found && !t.disarmed && t.pos.level == here.level && t.pos.distance(here) <= 1
            })
            .collect();
        let mut found = 0;
        for id in near {
            let trap = &self.traps[id];
            let seen = if trap.kind == TrapKind::Ward {
                let character = self.player().character.clone();
                let mut modifiers = self.find_modifiers();
                modifiers.extend(self.lore_modifier());
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Lore,
                    Difficulty::Hard,
                    modifiers,
                );
                let known = result.success;
                events.push(Event::Check(result));
                known
            } else {
                critical
                    || total + self.tell_bonus(trap.kind) >= tier_difficulty(trap.tier).target()
            };
            if seen {
                self.reveal_trap(id, events);
                found += 1;
            }
        }
        found
    }

    // ---- disarming -----------------------------------------------------

    /// Whether a trap is the one under the plinth of a puzzle.
    pub(crate) fn under_plinth(&self, id: usize) -> bool {
        self.traps[id].on.is_some_and(|on| {
            self.puzzles()
                .iter()
                .any(|p| p.seal == on && p.template == crate::puzzle::Template::Plinth)
        })
    }

    /// What bears on disarming one trap: the works under a plinth are
    /// one step harder to get at than a trap of their tier.
    pub fn disarm_modifiers_for(&self, id: usize) -> Vec<Modifier> {
        let mut out = self.disarm_modifiers();
        if self.under_plinth(id) {
            out.push(Modifier::new("under a plinth", -2));
        }
        out
    }

    pub fn disarm_modifiers(&self) -> Vec<Modifier> {
        let mut out = self.find_modifiers();
        out.extend(self.pace_modifier());
        out
    }

    /// Chance in percent of disarming a trap right now.
    pub fn disarm_chance(&self, id: usize) -> u32 {
        check::chance(
            &self.player().character,
            Skill::Crafting,
            tier_difficulty(self.traps[id].tier),
            &self.disarm_modifiers_for(id),
        )
    }

    /// Ten turns with Crafting. Failing by three or more springs it.
    pub(crate) fn disarm(&mut self, id: usize, events: &mut Vec<Event>) -> u32 {
        self.disarm_from(id, self.player().pos, events)
    }

    /// Telekinesis lets the looter reach the works, but the check and
    /// the consequences of springing the trap still apply.
    pub(crate) fn disarm_from(
        &mut self,
        id: usize,
        reach: GridPos,
        events: &mut Vec<Event>,
    ) -> u32 {
        let Some(trap) = self.traps.get(id).cloned() else {
            return cost::FREE;
        };
        let here = self.player().pos;
        if !trap.found || !trap.is_armed() || !reach.is_adjacent(trap.pos) || self.in_pit() {
            events.push(Event::Message("You can't get at that.".into()));
            return cost::FREE;
        }
        let character = self.player().character.clone();
        let modifiers = self.disarm_modifiers_for(id);
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Crafting,
            tier_difficulty(trap.tier),
            modifiers,
        );
        let (success, short, fumble) =
            (result.success, result.target - result.total, result.fumble);
        events.push(Event::Check(result));
        let name = trap.kind.name();
        if success {
            self.traps[id].disarmed = true;
            events.push(Event::Message(match trap.kind {
                k if k.is_pit() => "You wedge the lid of the pit so that it will bear weight.".into(),
                TrapKind::Crossbow => {
                    "You cut the cord and ease the bow off its string. It will not loose now."
                        .into()
                }
                TrapKind::Ward => {
                    "You scrape the dark out of the letters, one stroke at a time and in the right order. The word is only a word now."
                        .into()
                }
                _ => format!("You find the pin that holds the {name} and make it safe."),
            }));
        } else if short >= 3 || fumble {
            events.push(Event::Message(format!(
                "Your hand slips, and the {name} goes off."
            )));
            self.spring(id, here, false, events);
        } else {
            events.push(Event::Message(format!(
                "The {name} is still set. You have not made it worse."
            )));
        }
        self.paced(DISARM_TURNS * 100)
    }

    // ---- springing -----------------------------------------------------

    /// The looter has stepped on a cell: whatever is set in its floor
    /// goes off, and an open pit is climbed down into.
    pub(crate) fn tread(&mut self, from: GridPos, forewarned: bool, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let Some(id) = self.floor_trap_at(here) else {
            return;
        };
        if self.traps[id].is_open_pit() {
            self.in_pit = Some(id);
            events.push(Event::Message(
                "You let yourself down into the open pit. Getting out the other side is a climb."
                    .into(),
            ));
        } else if self.traps[id].kind.is_open_work() {
            // It goes by the clock, not by the foot.
        } else if self.traps[id].is_armed() {
            if self.plate_stays_up(id, events) {
                return;
            }
            if forewarned && self.traps[id].kind.has_plate() && self.steps_over(events) {
                return;
            }
            self.spring(id, from, forewarned, events);
        }
    }

    /// Whatever is built into a structure goes off as it opens or
    /// breaks.
    pub(crate) fn spring_attached(&mut self, on: StructureId, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let ids: Vec<usize> = (0..self.traps.len())
            .filter(|i| self.traps[*i].on == Some(on) && self.traps[*i].is_armed())
            .collect();
        for id in ids {
            self.spring(id, here, false, events);
        }
    }

    /// Creeping over a plate the looter knows of.
    fn steps_over(&mut self, events: &mut Vec<Event>) -> bool {
        let character = self.player().character.clone();
        let mut modifiers = self.find_modifiers();
        modifiers.extend(self.burden_modifier());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            Difficulty::Easy,
            modifiers,
        );
        let over = result.success;
        events.push(Event::Check(result));
        let t = crate::engines::words();
        let line = if over {
            &t.stepped_over
        } else {
            &t.not_stepped_over
        };
        events.push(Event::Message(line.clone()));
        over
    }

    pub(crate) fn avoid_roll(
        &mut self,
        kind: TrapKind,
        forewarned: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        let (skill, difficulty) = kind.avoid();
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        if skill == Skill::Dodge {
            modifiers.extend(self.burden_modifier());
            if self.sight().brightness(self.player().pos) == 0 || self.blinded() {
                modifiers.push(Modifier::new("darkness", -3));
            }
            if forewarned {
                modifiers.push(Modifier::new("forewarned", 2));
            }
        }
        let result = check::check(&mut self.play_rng, &character, skill, difficulty, modifiers);
        let ok = result.success;
        events.push(Event::Check(result));
        ok
    }

    pub(crate) fn trap_harm(
        &mut self,
        kind: TrapKind,
        damage: i32,
        location: Location,
        armoured: bool,
        events: &mut Vec<Event>,
    ) {
        self.last_harm = format!("a {}", kind.name());
        // Catlike: whatever a trap does to one who failed to dodge it, it
        // does by half.
        let damage = if kind.avoid().0 == Skill::Dodge && self.perk(crate::perk::Perk::Catlike) {
            events.push(Event::Message(crate::perk::words().say("catlike", &[])));
            damage / 2
        } else {
            damage
        };
        self.hurt_player_with(damage, location, ActorKind::Looter, armoured, events);
    }

    /// A trap goes off. `from` is where the looter stood before the
    /// step that set it off, and where they end up if they get clear.
    pub(crate) fn spring(
        &mut self,
        id: usize,
        from: GridPos,
        forewarned: bool,
        events: &mut Vec<Event>,
    ) {
        let trap = self.traps[id].clone();
        let kind = trap.kind;
        let here = self.player().pos;
        let on_it = here == trap.pos && !kind.is_attached();
        let in_reach = on_it || here.is_adjacent(trap.pos);
        self.traps[id].found = true;
        self.traps[id].sprung = kind != TrapKind::Blade && !kind.is_open_work();
        if kind.is_engine() {
            self.make_noise(
                trap.pos,
                kind.loudness(),
                kind.sound(),
                ActorId::PLAYER,
                true,
                events,
            );
            return self.spring_engine(id, events);
        }
        self.make_noise(
            trap.pos,
            kind.loudness(),
            kind.sound(),
            ActorId::PLAYER,
            true,
            events,
        );
        let say = |events: &mut Vec<Event>, text: &str| {
            events.push(Event::Message(text.to_string()));
        };
        let back = |w: &mut World, events: &mut Vec<Event>| {
            if w.player().pos != from {
                let was = w.player().pos;
                w.player_mut().pos = from;
                events.push(Event::ActorMoved {
                    actor: ActorId::PLAYER,
                    from: was,
                    to: from,
                });
            }
        };
        match kind {
            TrapKind::Pit | TrapKind::SpikedPit | TrapKind::LiddedPit => {
                if !on_it {
                    say(
                        events,
                        "The floor drops away. There is a pit where the flagstones were.",
                    );
                    return;
                }
                say(events, "The floor tips under you.");
                if self.avoid_roll(kind, forewarned, events) {
                    say(
                        events,
                        "You throw yourself back and land on the edge. The pit stands open.",
                    );
                    back(self, events);
                    return;
                }
                self.in_pit = Some(id);
                say(
                    events,
                    "You go down with it, twice your height, onto stone.",
                );
                self.trap_harm(kind, 4, Location::Legs, false, events);
                if kind == TrapKind::SpikedPit && self.over.is_none() {
                    say(events, "There are spears set in the bottom, points up.");
                    // The shallow graves have blunter ones.
                    let harm = if trap.tier == 1 { 5 } else { 8 };
                    self.trap_harm(kind, harm, Location::Legs, false, events);
                }
                if kind == TrapKind::LiddedPit {
                    self.traps[id].lid_shut = true;
                    say(events, "Overhead the lid swings shut, and it is dark.");
                }
            }
            TrapKind::Blade => {
                if !in_reach {
                    return;
                }
                say(
                    events,
                    "Something bright comes out of the wall at waist height.",
                );
                self.hands_in_the_trap(trap.pos, 9, true, events);
                if self.avoid_roll(kind, forewarned, events) {
                    say(
                        events,
                        "You drop under it. It goes back into the wall and waits.",
                    );
                } else {
                    let location = if self.play_rng.percent(50) {
                        Location::Body
                    } else {
                        Location::Legs
                    };
                    self.trap_harm(kind, 9, location, true, events);
                }
            }
            TrapKind::Spears => {
                if !in_reach {
                    return;
                }
                say(events, "Spear points come up through the floor.");
                self.hands_in_the_trap(trap.pos, 7, true, events);
                if self.avoid_roll(kind, forewarned, events) {
                    say(events, "You are off the stone before they are through it.");
                    back(self, events);
                } else {
                    self.trap_harm(kind, 7, Location::Legs, true, events);
                }
            }
            TrapKind::Block => {
                say(events, "A stone of the roof lets go.");
                if on_it {
                    if self.avoid_roll(kind, forewarned, events) {
                        say(events, "You are out from under it by a hand's width.");
                    } else {
                        self.trap_harm(kind, 12, Location::Head, false, events);
                    }
                    back(self, events);
                }
                if self.player().pos != trap.pos && self.actor_at(trap.pos).is_none() {
                    let rubble = self.spawn_structure(StructureKind::Rubble, trap.pos);
                    self.structures[rubble.0 as usize].base_turns = 120;
                    say(
                        events,
                        "Where you stood there is a heap of broken stone, floor to roof.",
                    );
                }
            }
            TrapKind::Darts => {
                if !in_reach {
                    return;
                }
                say(events, "The wall spits darts.");
                self.hands_in_the_trap(trap.pos, 5, true, events);
                if self.avoid_roll(kind, forewarned, events) {
                    say(events, "They rattle off the far wall.");
                    return;
                }
                for _ in 0..3 {
                    if self.over.is_some() {
                        break;
                    }
                    let location = Location::from_d6(self.play_rng.range(1, 6) as u32);
                    self.trap_harm(kind, 3, location, true, events);
                }
                // What they were dipped in: weak in the upper tiers,
                // strong below.
                let drain = if trap.tier <= 2 { 2 } else { 4 };
                let p = self.player_mut();
                p.stamina = (p.stamina - drain).max(0);
                say(
                    events,
                    &format!("The points were dipped in something. Your arms go heavy ({drain} stamina)."),
                );
            }
            TrapKind::Crossbow => {
                if !in_reach {
                    return;
                }
                say(events, "A cord parts, and something in the dark lets go.");
                self.hands_in_the_trap(trap.pos, 7, true, events);
                if self.avoid_roll(kind, forewarned, events) {
                    say(
                        events,
                        "The bolt goes past your ear and breaks on the wall.",
                    );
                } else {
                    self.trap_harm(kind, 7, Location::Body, true, events);
                }
            }
            TrapKind::ChokingGas | TrapKind::SleepingGas | TrapKind::PanicGas => {
                say(
                    events,
                    "Clay cracks under the flagstone, and something that is not air comes up through the joints.",
                );
                self.clouds.push(Cloud {
                    kind,
                    pos: trap.pos,
                    until: self.turn() + CLOUD_TURNS,
                    spent: false,
                });
            }
            TrapKind::Slab => {
                say(
                    events,
                    "The pin goes, and the slab comes down in its groove.",
                );
                if on_it {
                    let beyond = GridPos::new(
                        here.level,
                        here.x + (here.x - from.x),
                        here.y + (here.y - from.y),
                    );
                    let through = self.avoid_roll(kind, forewarned, events)
                        && self.is_passable(beyond)
                        && self.actor_at(beyond).is_none();
                    if through {
                        self.player_mut().pos = beyond;
                        events.push(Event::ActorMoved {
                            actor: ActorId::PLAYER,
                            from: here,
                            to: beyond,
                        });
                        say(
                            events,
                            "You are through before it lands. The way back is shut.",
                        );
                    } else {
                        back(self, events);
                        say(events, "You get clear of it, on the side you came from.");
                    }
                }
                if self.actor_at(trap.pos).is_none() {
                    self.spawn_structure(StructureKind::Portcullis, trap.pos);
                }
            }
            TrapKind::Water => self.start_flood(id, events),
            // Handed on above.
            TrapKind::Pendulum
            | TrapKind::RollingStone
            | TrapKind::Volley
            | TrapKind::GraveFire
            | TrapKind::Cracked
            | TrapKind::OilFlint => {}
            TrapKind::Ward => {
                say(
                    events,
                    "The word on the seal goes out like a coal, and something a long way down takes notice.",
                );
                let rise = self.dread_rise(2);
                self.player_mut().dread += rise;
                // The answer: whatever sleeps on this level does not
                // sleep now.
                let sleepers: Vec<ActorId> = self
                    .actors()
                    .filter(|(_, a)| {
                        a.alive && a.mind.state == State::Dormant && a.pos.level == trap.pos.level
                    })
                    .map(|(id, _)| id)
                    .collect();
                for sleeper in sleepers {
                    self.start_hunting(sleeper, true, events);
                }
                say(events, "Your dread rises by 2.");
            }
        }
    }

    // ---- gas -----------------------------------------------------------

    /// The cloud the looter is standing in.
    pub fn cloud_here(&self) -> Option<TrapKind> {
        self.gas_here().map(|(kind, _)| kind)
    }

    /// The gas the looter stands in, and the turn it thins out.
    pub(crate) fn gas_here(&self) -> Option<(TrapKind, u64)> {
        let here = self.player().pos;
        self.clouds
            .iter()
            .find(|c| c.pos.level == here.level && c.pos.distance(here) <= 1)
            .map(|c| (c.kind, c.until))
    }

    /// Each whole turn in a cloud: choke, sleep or panic, unless the
    /// body or the nerve holds.
    pub(crate) fn breathe(&mut self, turns: u32, events: &mut Vec<Event>) {
        let now = self.turn();
        self.clouds.retain(|c| c.until > now);
        for _ in 0..turns.min(CLOUD_TURNS as u32) {
            if self.over.is_some() || self.under(crate::potions::Potion::ClearBreath) {
                return;
            }
            let here = self.player().pos;
            let Some(i) = self
                .clouds
                .iter()
                .position(|c| c.pos.level == here.level && c.pos.distance(here) <= 1)
            else {
                return;
            };
            let cloud = self.clouds[i];
            if cloud.spent {
                continue;
            }
            let held = self.avoid_roll(cloud.kind, false, events);
            match cloud.kind {
                TrapKind::ChokingGas => {
                    if !held {
                        let p = self.player_mut();
                        p.stamina = (p.stamina - 3).max(0);
                        events.push(Event::Message(
                            "The air burns going down. You cough until you can hardly stand (3 stamina). Get out of it."
                                .into(),
                        ));
                    }
                }
                TrapKind::SleepingGas => {
                    self.clouds[i].spent = true;
                    if held {
                        events.push(Event::Message(
                            "Your head swims and your knees go, and you stay on your feet anyway."
                                .into(),
                        ));
                    } else {
                        let until = self.player().next_time + SLEEP_TURNS * TURN;
                        self.player_mut().next_time = until;
                        self.asleep_until = until;
                        events.push(Event::Message(
                            "Your knees go first. You sleep where you fall, for thirty turns or until something hurts you."
                                .into(),
                        ));
                    }
                }
                _ => {
                    self.clouds[i].spent = true;
                    if held {
                        events.push(Event::Message(
                            "Your heart hammers at nothing. You know it is the air, and that helps."
                                .into(),
                        ));
                    } else {
                        let rise = self.dread_rise(4);
                        self.player_mut().dread += rise;
                        events.push(Event::Message(format!(
                            "Every shadow has something in it. It is the air, and knowing that does not help. Your dread rises by {rise}."
                        )));
                    }
                }
            }
        }
    }

    // ---- out of a pit --------------------------------------------------

    /// A step from the bottom of a pit is a climb: by rope if one is
    /// carried, or bare-handed with Dodge at Hard and a fall on
    /// failure. A shut lid has to be heaved up first, Might at Hard.
    pub(crate) fn climb_out(&mut self, dir: Dir8, events: &mut Vec<Event>) -> u32 {
        let Some(id) = self.in_pit else {
            return cost::FREE;
        };
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        let (dx, dy) = dir.delta();
        let here = self.player().pos;
        let target = here.offset(dx, dy);
        if !self.is_passable(target) || self.actor_at(target).is_some() {
            return fail("There is no way up on that side.");
        }
        let burden = self.burden();
        if burden >= crate::carry::Burden::Overloaded {
            return fail("Not under this load. Something has to stay in the pit.");
        }
        let effort = if burden == crate::carry::Burden::Burdened {
            2
        } else {
            1
        };
        if self.player().stamina < effort {
            return fail("You are too spent to climb. Rest first.");
        }
        let turns = PIT_CLIMB_TURNS * effort as u32 * 100;
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        modifiers.extend(self.nailed_soles());
        self.player_mut().stamina -= effort;
        self.toiling = true;
        if self.traps[id].lid_shut {
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Might,
                Difficulty::Hard,
                modifiers,
            );
            let up = result.success;
            events.push(Event::Check(result));
            if up {
                self.traps[id].lid_shut = false;
                events.push(Event::Message(
                    "You get your shoulders under the lid and heave. It swings up and stays."
                        .into(),
                ));
            } else {
                events.push(Event::Message(
                    "The lid lifts a hand's width and comes down again.".into(),
                ));
            }
            self.make_noise(here, 5, Sound::StoneLid, ActorId::PLAYER, true, events);
            return turns;
        }
        let roped = self.best_tool(ItemKind::Rope).is_some();
        let out = if roped {
            events.push(Event::Message(
                "You throw a loop of rope over the edge, find something for it to bite on, and haul yourself out."
                    .into(),
            ));
            true
        } else {
            modifiers.extend(self.burden_modifier());
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Dodge,
                Difficulty::Hard,
                modifiers,
            );
            let ok = result.success;
            events.push(Event::Check(result));
            ok
        };
        self.make_noise(here, 2, Sound::RopeClimb, ActorId::PLAYER, true, events);
        if out {
            self.in_pit = None;
            self.player_mut().pos = target;
            events.push(Event::ActorMoved {
                actor: ActorId::PLAYER,
                from: here,
                to: target,
            });
            if !roped {
                events.push(Event::Message(
                    "Fingers in the joints of the stone, you get over the edge.".into(),
                ));
            }
        } else {
            events.push(Event::Message(
                "Halfway up your hold gives, and you are at the bottom again.".into(),
            ));
            self.trap_harm(TrapKind::Pit, 2, Location::Legs, false, events);
        }
        turns
    }

    // ---- locks and spikes ----------------------------------------------

    /// The key the looter carries for a lock, if any.
    pub fn key_for(&self, id: StructureId) -> Option<crate::entity::ItemId> {
        self.carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == ItemKind::Key && self.item(*i).opens == Some(id))
    }

    /// Chance in percent of picking a lock right now.
    pub fn pick_chance(&self) -> u32 {
        check::chance(
            &self.player().character,
            Skill::Crafting,
            Difficulty::Standard,
            &self.disarm_modifiers(),
        )
    }

    /// Turns the key the looter carries for it, or works the lock with
    /// picks: Crafting at Standard, five turns, and a fumble breaks the
    /// picks.
    pub(crate) fn unlock(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (name, at) = (st.kind.name(), st.pos);
        if !st.locked || !self.player().pos.is_adjacent(at) {
            events.push(Event::Message("You can't do that from here.".into()));
            return cost::FREE;
        }
        if self.key_for(id).is_some() {
            self.structures[id.0 as usize].locked = false;
            events.push(Event::Message(format!(
                "The key turns, stiffly. The {name} is unlocked."
            )));
            self.make_noise(at, 1, Sound::LockTurn, ActorId::PLAYER, true, events);
            return cost::OPEN_CLOSE;
        }
        let Some((picks, _)) = self.best_tool(ItemKind::Lockpicks) else {
            events.push(Event::Message(format!(
                "The {name} is locked, and you have neither its key nor picks. It can still be broken."
            )));
            return cost::FREE;
        };
        let character = self.player().character.clone();
        let modifiers = self.disarm_modifiers();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Crafting,
            Difficulty::Standard,
            modifiers,
        );
        let (open, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        self.make_noise(at, 1, Sound::LockTurn, ActorId::PLAYER, true, events);
        if open {
            self.structures[id.0 as usize].locked = false;
            events.push(Event::Message(format!(
                "The wards give one after another. The {name} is unlocked."
            )));
        } else if fumble {
            self.destroy_item(picks);
            events.push(Event::Message(
                "A pick snaps off in the lock. The rest of the set is no use without it.".into(),
            ));
        } else {
            events.push(Event::Message("The lock does not give. Not yet.".into()));
        }
        self.paced(PICK_TURNS * 100)
    }

    /// Hammers a spike under a shut door so that it will not open from
    /// either side, or knocks one out again.
    pub(crate) fn spike_door(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let at = st.pos;
        if st.kind != StructureKind::Door
            || st.state != OpenState::Closed
            || !self.player().pos.is_adjacent(at)
        {
            events.push(Event::Message(
                "Only a shut door in reach can be spiked.".into(),
            ));
            return cost::FREE;
        }
        if let Some(nail) = self.nail_in(id) {
            return self.pull_nail(nail, events);
        }
        if st.spiked {
            self.structures[id.0 as usize].spiked = false;
            events.push(Event::Message(
                "You knock the spike out from under the door.".into(),
            ));
            self.make_noise(at, 3, Sound::SpikeDriven, ActorId::PLAYER, true, events);
            return cost::OPEN_CLOSE;
        }
        let Some((spikes, _)) = self.best_tool(ItemKind::Spikes) else {
            events.push(Event::Message("You have no spikes.".into()));
            return cost::FREE;
        };
        let left = self.item(spikes).count.saturating_sub(1);
        if left == 0 {
            self.destroy_item(spikes);
        } else {
            self.items[spikes.0 as usize].count = left;
        }
        self.structures[id.0 as usize].spiked = true;
        events.push(Event::Message(
            "You drive a spike under the door with the flat of your weapon. Nothing with hands will open it without a fight."
                .into(),
        ));
        self.make_noise(at, 4, Sound::SpikeDriven, ActorId::PLAYER, true, events);
        cost::OPEN_CLOSE
    }

    /// A creature at a spiked door: its Might and two dice against 14
    /// each turn it tries. Returns true once the spike gives.
    pub(crate) fn creature_forces_spike(
        &mut self,
        creature: ActorId,
        door: StructureId,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.nail_in(door).is_some() {
            self.nail_holds(door, events);
            return false;
        }
        let might = self.actor(creature).kind.stats().map_or(0, |s| s.might);
        let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6) + might;
        let at = self.structure(door).pos;
        self.make_noise(at, 6, Sound::DoorStuck, creature, false, events);
        if roll >= 14 {
            self.structures[door.0 as usize].spiked = false;
            if self.player().pos.distance(at) <= 8 {
                events.push(Event::Message(
                    "The spike shrieks across the stone and the door jumps in its frame.".into(),
                ));
            }
            true
        } else {
            false
        }
    }

    /// The hand an item in it could probe ahead with.
    pub(crate) fn probe_in_hand(&self) -> bool {
        [EquipSlot::MainHand, EquipSlot::OffHand]
            .into_iter()
            .filter_map(|s| self.player().equipment[s.index()])
            .any(|i| {
                matches!(
                    self.item(i).kind,
                    ItemKind::Spear
                        | ItemKind::OldStandfast
                        | ItemKind::Shovel
                        | ItemKind::Pike
                        | ItemKind::Halberd
                        | ItemKind::Quarterstaff
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, ItemDest};
    use crate::background::Background;
    use crate::entity::ItemLocation;
    use crate::world::{Interaction, InteractionTarget};

    const HALL: [&str; 5] = [
        "##########",
        "#@.......#",
        "#........#",
        "#........#",
        "##########",
    ];
    const TRAP: GridPos = GridPos {
        level: 1,
        x: 3,
        y: 1,
    };

    fn hall(background: Background, seed: u64) -> World {
        World::from_rows(&HALL, background, seed)
    }

    /// Walks east onto the trap two tiles off, with it unfound and
    /// unnoticed.
    fn walk_onto(w: &mut World, kind: TrapKind) -> (usize, Vec<Event>) {
        let id = w.add_trap(kind, TRAP, 1);
        w.traps[id].glanced = true;
        w.perform(Action::Move(Dir8::E));
        let events = w.perform(Action::Move(Dir8::E));
        (id, events)
    }

    fn dodged(events: &[Event]) -> Option<bool> {
        events.iter().find_map(|e| match e {
            Event::Check(c) if c.skill == Skill::Dodge => Some(c.success),
            _ => None,
        })
    }

    #[test]
    fn a_nose_for_it_smells_the_gas_before_the_foot_comes_down() {
        for (poisons, smelled) in [(6, true), (5, false)] {
            let mut w = hall(Background::Thief, 3);
            while w.player().character.skill(Skill::Poisons) < poisons {
                w.player_mut().character.raise_skill(Skill::Poisons);
            }
            let (id, events) = walk_onto(&mut w, TrapKind::ChokingGas);
            assert_eq!(w.traps[id].sprung, !smelled, "{events:?}");
            let line = events
                .iter()
                .any(|e| matches!(e, Event::Message(m) if m.contains("Gas, waiting")));
            assert_eq!(line, smelled);
            if smelled {
                assert!(w.traps[id].found);
                assert_ne!(w.player().pos, TRAP);
            }
        }
    }

    #[test]
    fn every_trap_is_a_row_of_the_table() {
        for kind in TrapKind::ALL {
            let (lo, hi) = kind.tiers();
            assert!(
                (1..=5).contains(&lo) && lo <= hi && hi <= 5,
                "{}",
                kind.name()
            );
            assert!(!kind.tell().is_empty());
            assert!((0..=9).contains(&kind.loudness()));
        }
        assert_eq!(TrapKind::Pit.avoid(), (Skill::Dodge, Difficulty::Standard));
        assert_eq!(TrapKind::Blade.avoid(), (Skill::Dodge, Difficulty::Hard));
        assert_eq!(
            TrapKind::SleepingGas.avoid(),
            (Skill::Brawn, Difficulty::Hard)
        );
        assert_eq!(TrapKind::Block.loudness(), 9);
        assert_eq!(tier_difficulty(1), Difficulty::Standard);
        assert_eq!(tier_difficulty(3), Difficulty::Hard);
        assert_eq!(tier_difficulty(5), Difficulty::Heroic);
    }

    #[test]
    fn a_pit_is_dodged_or_fallen_into_at_the_odds_of_the_check() {
        let mut fell = 0;
        let n = 300;
        let mut expected = 0;
        for seed in 0..n {
            let mut w = hall(Background::Thief, seed);
            // They carry no light: the dark is -3.
            expected = check::chance(
                &w.player().character,
                Skill::Dodge,
                Difficulty::Standard,
                &[Modifier::new("darkness", -3)],
            );
            let (id, events) = walk_onto(&mut w, TrapKind::Pit);
            assert!(w.traps[id].found && w.traps[id].sprung);
            assert!(w.loudest >= 6);
            match dodged(&events) {
                Some(true) => {
                    assert!(!w.in_pit());
                    assert_eq!(w.player().pos, TRAP.offset(-1, 0), "back on the edge");
                    assert!(w.player().health.wounds.is_empty());
                }
                Some(false) => {
                    fell += 1;
                    assert!(w.in_pit());
                    assert_eq!(w.player().pos, TRAP);
                }
                None => panic!("no Dodge roll"),
            }
        }
        let got = 100 - fell * 100 / n as u32;
        assert!(
            got.abs_diff(expected) <= 8,
            "dodged {got}% of the time against {expected}%"
        );
    }

    #[test]
    fn what_stands_at_the_edge_of_a_pit_is_fought_from_below() {
        let mut w = hall(Background::Warrior, 1);
        let id = w.add_trap(TrapKind::Pit, TRAP, 1);
        w.traps[id].sprung = true;
        w.traps[id].found = true;
        w.perform(Action::Move(Dir8::E));
        w.perform(Action::Move(Dir8::E));
        assert!(w.in_pit());
        w.spawn_actor(crate::actor::ActorKind::BoneWalker, TRAP.offset(1, 0))
            .expect("room for it");
        let events = w.perform(Action::Move(Dir8::E));
        let roll = events
            .iter()
            .find_map(|e| match e {
                Event::Attack(r) => Some(r.clone()),
                _ => None,
            })
            .expect("a blow, not a climb");
        assert!(roll
            .parts
            .iter()
            .any(|m| m.label == "striking up from a pit"));
        assert!(w.in_pit(), "and the looter is still down there");
        assert!(w.defence(false).1.iter().any(|m| m.label == "down a pit"));
    }

    #[test]
    fn out_of_a_pit_is_a_rope_or_a_hard_climb() {
        // With a rope: five turns and out.
        let mut w = hall(Background::Thief, 1);
        let id = w.add_trap(TrapKind::Pit, TRAP, 1);
        w.traps[id].sprung = true;
        w.traps[id].found = true;
        w.perform(Action::Move(Dir8::E));
        w.perform(Action::Move(Dir8::E));
        assert!(w.in_pit(), "an open pit can be climbed down into");
        assert!(
            w.player().health.wounds.is_empty(),
            "and that does not hurt"
        );
        assert!(w.best_tool(ItemKind::Rope).is_some(), "thieves carry rope");
        let t = w.turn();
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.turn() - t, 5);
        assert!(!w.in_pit());
        assert_eq!(w.player().pos, TRAP.offset(1, 0));

        // Without one: Dodge at Hard, and a fall on failure.
        let (mut out, mut fallen) = (0, 0);
        for seed in 0..60 {
            let mut w = hall(Background::Warrior, seed);
            for i in w.carried_items() {
                if w.item(i).kind == ItemKind::Rope {
                    w.destroy_item(i);
                }
            }
            let id = w.add_trap(TrapKind::Pit, TRAP, 1);
            w.traps[id].sprung = true;
            w.perform(Action::Move(Dir8::E));
            w.perform(Action::Move(Dir8::E));
            let events = w.perform(Action::Move(Dir8::E));
            match dodged(&events) {
                Some(true) => {
                    out += 1;
                    assert!(!w.in_pit());
                }
                Some(false) => {
                    fallen += 1;
                    assert!(w.in_pit());
                }
                None => panic!("no climb roll"),
            }
        }
        assert!(out > 0 && fallen > 0, "{out} out, {fallen} fallen");
    }

    #[test]
    fn a_lidded_pit_shuts_over_whoever_is_in_it() {
        for seed in 0..40 {
            let mut w = hall(Background::Barbarian, seed);
            let (id, events) = walk_onto(&mut w, TrapKind::LiddedPit);
            if dodged(&events) != Some(false) || w.death().is_some() {
                continue;
            }
            assert!(w.traps[id].lid_shut);
            // Heave until it gives; only then is there a climb.
            for _ in 0..40 {
                if !w.traps[id].lid_shut {
                    break;
                }
                w.player_mut().stamina = 10;
                let events = w.perform(Action::Move(Dir8::E));
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::Check(c) if c.skill == Skill::Might)));
                assert!(w.in_pit());
            }
            assert!(!w.traps[id].lid_shut);
            return;
        }
        panic!("nobody fell in");
    }

    #[test]
    fn a_known_trap_is_not_walked_onto_but_can_be_sneaked_onto() {
        let mut w = hall(Background::Thief, 3);
        let id = w.add_trap(TrapKind::Spears, TRAP, 2);
        w.traps[id].found = true;
        w.perform(Action::Move(Dir8::E));
        let (at, t) = (w.player().pos, w.time());
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!((w.player().pos, w.time()), (at, t));
        assert!(matches!(&events[0], Event::Message(m) if m.contains("floor spears")));
        // Picking their way, they are forewarned.
        let events = w.perform(Action::Sneak(Dir8::E));
        let roll = events
            .iter()
            .find_map(|e| match e {
                Event::Check(c) if c.skill == Skill::Dodge => Some(c.clone()),
                _ => None,
            })
            .expect("a Dodge roll");
        assert!(roll
            .modifiers
            .iter()
            .any(|m| m.label == "forewarned" && m.value == 2));
        assert!(w.traps[id].sprung);
    }

    #[test]
    fn a_blade_swings_back_and_a_block_leaves_rubble() {
        let mut w = hall(Background::Knight, 5);
        let (id, _) = walk_onto(&mut w, TrapKind::Blade);
        assert!(w.traps[id].is_armed(), "it resets itself");
        assert!(w.traps[id].found);

        let mut w = hall(Background::Thief, 5);
        let (_, _) = walk_onto(&mut w, TrapKind::Block);
        if w.death().is_none() {
            assert_eq!(w.player().pos, TRAP.offset(-1, 0));
        }
        let cell = w.levels[1].cell(TRAP.x, TRAP.y).unwrap();
        assert_eq!(cell.structures.len(), 1);
        assert_eq!(w.structure(cell.structures[0]).kind, StructureKind::Rubble);
        assert!(!w.is_passable(TRAP));
        assert!(w.loudest >= 9);
    }

    #[test]
    fn falls_ignore_armour_and_darts_do_not() {
        // The same knight in mail: a pit hurts as much as it hurts
        // anyone, darts mostly rattle off.
        let mut wounds_from_darts = 0;
        let mut wounds_from_pits = 0;
        for seed in 0..80 {
            let mut w = hall(Background::Knight, seed);
            let (_, events) = walk_onto(&mut w, TrapKind::Darts);
            if dodged(&events) == Some(false) {
                wounds_from_darts += w.player().health.wounds.len();
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::Message(m) if m.contains("dipped"))));
            }
            let mut w = hall(Background::Knight, seed);
            let (_, events) = walk_onto(&mut w, TrapKind::SpikedPit);
            if dodged(&events) == Some(false) {
                wounds_from_pits += w.player().health.wounds.len();
            }
        }
        assert!(wounds_from_pits > 0);
        assert!(
            wounds_from_darts < wounds_from_pits,
            "{wounds_from_darts} from darts, {wounds_from_pits} from pits"
        );
    }

    #[test]
    fn a_search_finds_traps_by_tier_and_a_glance_sometimes_does() {
        // A search beside it, with a roll that makes Standard, finds a
        // tier 1 trap and not a tier 5 one.
        let (mut easy, mut deep) = (0, 0);
        for seed in 0..60 {
            let mut w = hall(Background::Thief, seed);
            let a = w.add_trap(TrapKind::Pit, GridPos::new(1, 2, 1), 1);
            let b = w.add_trap(TrapKind::Blade, GridPos::new(1, 2, 2), 5);
            w.traps[a].glanced = true;
            w.traps[b].glanced = true;
            w.perform(Action::Search);
            easy += w.traps[a].found as u32;
            deep += w.traps[b].found as u32;
            assert!(!w.traps[b].found || w.traps[a].found);
        }
        assert!(easy > 20, "{easy} of 60");
        assert!(deep < easy / 2, "{deep} against {easy}");
        // In passing: one roll each, and never a second.
        let mut seen = 0;
        for seed in 0..100 {
            let mut w = hall(Background::Thief, seed);
            let id = w.add_trap(TrapKind::Pit, GridPos::new(1, 4, 1), 1);
            // In the dark nothing is seen in passing.
            w.perform(Action::Move(Dir8::S));
            assert!(!w.traps[id].glanced);
            let (torch, how) = w.light_command().expect("a torch in the pack");
            w.perform(Action::Interact(InteractionTarget::Item(torch), how));
            w.perform(Action::Move(Dir8::NE));
            assert!(w.traps[id].glanced);
            seen += w.traps[id].found as u32;
        }
        assert!(seen > 5 && seen < 95, "{seen} of 100");
        // What is found shows in the menu, with its tell.
        let mut w = hall(Background::Thief, 1);
        let id = w.add_trap(TrapKind::Darts, GridPos::new(1, 2, 1), 1);
        assert!(w.interactions_at(GridPos::new(1, 2, 1)).is_empty());
        w.traps[id].found = true;
        let offered = w.interactions_at(GridPos::new(1, 2, 1));
        assert_eq!(
            offered[0],
            (InteractionTarget::Trap(id as u32), Interaction::Disarm)
        );
    }

    #[test]
    fn disarming_takes_ten_turns_and_a_bad_failure_springs_it() {
        let (mut safe, mut sprung, mut still) = (0, 0, 0);
        for seed in 0..120 {
            let mut w = hall(Background::Thief, seed);
            let pos = GridPos::new(1, 2, 1);
            let id = w.add_trap(TrapKind::Spears, pos, 2);
            w.traps[id].found = true;
            let t = w.turn();
            let events = w.perform(Action::Interact(
                InteractionTarget::Trap(id as u32),
                Interaction::Disarm,
            ));
            assert_eq!(w.turn() - t, 10);
            let roll = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) if c.skill == Skill::Crafting => Some(c.clone()),
                    _ => None,
                })
                .expect("a Crafting roll");
            if roll.success {
                safe += 1;
                assert!(w.traps[id].disarmed);
                // Made safe, it is walked over.
                w.perform(Action::Move(Dir8::E));
                assert_eq!(w.player().pos, pos);
                assert!(w.player().health.wounds.is_empty());
            } else if roll.target - roll.total >= 3 || roll.fumble {
                sprung += 1;
                assert!(w.traps[id].sprung);
            } else {
                still += 1;
                assert!(w.traps[id].is_armed());
            }
        }
        assert!(
            safe > 0 && sprung > 0 && still > 0,
            "{safe} {sprung} {still}"
        );
    }

    #[test]
    fn gas_hangs_for_twenty_turns_and_chokes_whoever_stays() {
        let mut w = hall(Background::Mage, 2);
        let (_, _) = walk_onto(&mut w, TrapKind::ChokingGas);
        assert_eq!(w.cloud_here(), Some(TrapKind::ChokingGas));
        let before = w.player().stamina;
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert!(
            w.player().stamina < before,
            "a mage does not hold their breath for long"
        );
        // Out of it, three tiles off, the air is clean.
        let mut w = hall(Background::Mage, 2);
        walk_onto(&mut w, TrapKind::ChokingGas);
        for _ in 0..3 {
            w.perform(Action::Move(Dir8::E));
        }
        assert_eq!(w.cloud_here(), None);
        for _ in 0..25 {
            w.perform(Action::Wait);
        }
        assert!(w.clouds().is_empty(), "it thins out");
    }

    #[test]
    fn sleeping_gas_costs_thirty_turns_and_panic_gas_four_dread() {
        let (mut slept, mut held) = (0, 0);
        for seed in 0..40 {
            let mut w = hall(Background::Mage, seed);
            walk_onto(&mut w, TrapKind::SleepingGas);
            let t = w.turn();
            w.perform(Action::Wait);
            if w.turn() - t > 20 {
                slept += 1;
                assert_eq!(w.turn() - t, 31);
            } else {
                held += 1;
            }
        }
        assert!(slept > held, "{slept} slept, {held} held");
        let mut panicked = 0;
        for seed in 0..40 {
            let mut w = hall(Background::Thief, seed);
            let before = w.player().dread;
            walk_onto(&mut w, TrapKind::PanicGas);
            w.perform(Action::Wait);
            if w.player().dread == before + 4 {
                panicked += 1;
            } else {
                assert_eq!(w.player().dread, before);
            }
        }
        assert!(panicked > 5, "{panicked} of 40");
    }

    #[test]
    fn a_trapped_lid_looses_when_opened_unless_it_was_found_and_cut() {
        let rows = ["#####", "#@C.#", "#####"];
        let chest_of = |w: &World| {
            *w.levels[1]
                .cell(2, 1)
                .unwrap()
                .structures
                .first()
                .expect("a chest")
        };
        let mut w = World::from_rows(&rows, Background::Thief, 4);
        let chest = chest_of(&w);
        let id = w.attach_trap(TrapKind::Crossbow, chest, 1);
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(chest),
            Interaction::Open,
        ));
        assert!(dodged(&events).is_some());
        assert!(w.traps[id].sprung);
        // Found first, and the cord cut, it opens like any other.
        for seed in 0..30 {
            let mut w = World::from_rows(&rows, Background::Thief, seed);
            let chest = chest_of(&w);
            let id = w.attach_trap(TrapKind::Crossbow, chest, 1);
            w.traps[id].found = true;
            w.perform(Action::Interact(
                InteractionTarget::Trap(id as u32),
                Interaction::Disarm,
            ));
            if !w.traps[id].disarmed {
                continue;
            }
            let events = w.perform(Action::Interact(
                InteractionTarget::Structure(chest),
                Interaction::Open,
            ));
            assert!(dodged(&events).is_none());
            return;
        }
        panic!("never disarmed");
    }

    #[test]
    fn a_ward_is_read_with_lore_and_answered_when_broken() {
        let rows = ["######", "#@C.b#", "######"];
        let mut w = World::from_rows(&rows, Background::Sorcerer, 4);
        let chest = *w.levels[1].cell(2, 1).unwrap().structures.first().unwrap();
        let id = w.attach_trap(TrapKind::Ward, chest, 2);
        // Detection does not find it; a search rolls Lore for it.
        let events = w.perform(Action::Search);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Check(c) if c.skill == Skill::Lore)));
        w.traps[id].found = false;
        let dread = w.player().dread;
        w.perform(Action::Interact(
            InteractionTarget::Structure(chest),
            Interaction::Open,
        ));
        assert_eq!(w.player().dread, dread + 2);
        let walker = w.find(ActorKind::BoneWalker);
        assert_eq!(w.actor(walker).mind.state, State::Hunting);
    }

    #[test]
    fn a_lock_wants_its_key_or_picks() {
        let rows = ["#####", "#@+.#", "#####"];
        let door_of = |w: &World| *w.levels[1].cell(2, 1).unwrap().structures.first().unwrap();
        let mut w = World::from_rows(&rows, Background::Warrior, 4);
        let door = door_of(&w);
        w.structures[door.0 as usize].locked = true;
        let target = InteractionTarget::Structure(door);
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Closed);
        // Neither key nor picks: nothing to be done but break it.
        let t = w.time();
        w.perform(Action::Interact(target, Interaction::Unlock));
        assert_eq!(w.time(), t);
        assert!(w.structure(door).locked);
        // The wrong key is no key.
        let bag = w.player_bag().unwrap();
        let key = w
            .spawn_item(ItemKind::Key, ItemLocation::Container(bag))
            .unwrap();
        w.perform(Action::Interact(target, Interaction::Unlock));
        assert!(w.structure(door).locked);
        w.items[key.0 as usize].opens = Some(door);
        w.perform(Action::Interact(target, Interaction::Unlock));
        assert!(!w.structure(door).locked);
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Open);

        // Picks: five turns a try, and it gives in the end.
        let mut w = World::from_rows(&rows, Background::Thief, 4);
        let door = door_of(&w);
        w.structures[door.0 as usize].locked = true;
        let bag = w.player_bag().unwrap();
        w.spawn_item(ItemKind::Lockpicks, ItemLocation::Container(bag));
        let target = InteractionTarget::Structure(door);
        let t = w.turn();
        w.perform(Action::Interact(target, Interaction::Unlock));
        assert_eq!(w.turn() - t, 5);
        for _ in 0..30 {
            if !w.structure(door).locked || w.best_tool(ItemKind::Lockpicks).is_none() {
                break;
            }
            w.perform(Action::Interact(target, Interaction::Unlock));
        }
        assert!(!w.structure(door).locked || w.best_tool(ItemKind::Lockpicks).is_none());
    }

    #[test]
    fn a_spiked_door_holds_what_comes_after_for_a_while() {
        let rows = ["########", "#@+...b#", "########"];
        let mut w = World::from_rows(&rows, Background::Thief, 3);
        let door = *w.levels[1].cell(2, 1).unwrap().structures.first().unwrap();
        let bag = w.player_bag().unwrap();
        w.spawn_item(ItemKind::Spikes, ItemLocation::Container(bag));
        let count = |w: &World| w.best_tool(ItemKind::Spikes).map(|(i, _)| w.item(i).count);
        let before = count(&w);
        let target = InteractionTarget::Structure(door);
        w.perform(Action::Interact(target, Interaction::Spike));
        assert!(w.structure(door).spiked);
        assert_eq!(count(&w), before.map(|n| n - 1));
        // It will not open for the looter either, until the spike is out.
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Closed);
        // What comes after has to beat it, and that takes more than
        // one try and is heard.
        let walker = w.find(ActorKind::BoneWalker);
        let mut tries = 0;
        let mut events = Vec::new();
        for _ in 0..50 {
            w.structures[door.0 as usize].spiked = true;
            while !w.creature_forces_spike(walker, door, &mut events) {
                tries += 1;
                assert!(tries < 5000);
            }
            assert!(!w.structure(door).spiked);
        }
        assert!(tries >= 25, "it holds more often than not: {tries} in 50");
        w.structures[door.0 as usize].spiked = true;
        w.perform(Action::Interact(target, Interaction::Spike));
        assert!(!w.structure(door).spiked, "knocked out again");
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Open);
    }

    #[test]
    fn the_belt_holds_two_small_things_and_gives_one_up_for_nothing_a_turn() {
        let mut w = hall(Background::Thief, 6);
        let belt = w.belt();
        let bag = w.player_bag().unwrap();
        let a = w
            .spawn_item(ItemKind::Bandage, ItemLocation::Container(bag))
            .unwrap();
        let b = w
            .spawn_item(ItemKind::OilFlask, ItemLocation::Container(bag))
            .unwrap();
        let long = w
            .spawn_item(ItemKind::Dagger, ItemLocation::Container(bag))
            .unwrap();
        let before = w.carried_weight();
        w.perform(Action::MoveItem(a, ItemDest::Container(belt, None)));
        w.perform(Action::MoveItem(b, ItemDest::Container(belt, None)));
        assert_eq!(w.container(belt).items().len(), 2);
        assert_eq!(w.carried_weight(), before, "it still weighs what it weighs");
        // Nothing longer than a hand.
        w.perform(Action::MoveItem(long, ItemDest::Container(belt, None)));
        assert_eq!(w.item(long).location, ItemLocation::Container(bag));
        // Free hands for what comes off the belt.
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            if let Some(held) = w.player().equipment[slot.index()] {
                w.destroy_item(held);
            }
        }
        let t = w.time();
        w.perform(Action::MoveItem(b, ItemDest::Equip(EquipSlot::OffHand)));
        assert_eq!(w.time(), t, "the first draw of a turn is free");
        w.perform(Action::MoveItem(a, ItemDest::Container(bag, None)));
        assert_eq!(w.time() - t, 100, "the second is not");
    }

    #[test]
    fn things_turn_on_their_side_and_stacks_halve() {
        let mut w = hall(Background::Thief, 6);
        let bag = w.player_bag().unwrap();
        let spear = w
            .spawn_item(ItemKind::Spear, ItemLocation::Ground(w.player().pos))
            .unwrap();
        assert_eq!(w.item_size(spear), (1, 4));
        w.perform(Action::Rotate(spear));
        assert_eq!(w.item_size(spear), (4, 1));
        assert!(w.move_to_container(spear, bag, None));
        let lies = |w: &World| {
            let cont = w.container(bag);
            let (_, x, y) = cont
                .items()
                .into_iter()
                .find(|(i, _, _)| *i == spear)
                .unwrap();
            (0..4).all(|d| cont.get(x + d, y) == Some(spear))
        };
        assert!(lies(&w), "four cells across");
        w.perform(Action::Rotate(spear));
        assert_eq!(w.item(spear).location, ItemLocation::Container(bag));
        // A purse halves, and the halves pour back together.
        let coins = w
            .spawn_item(ItemKind::Coins, ItemLocation::Container(bag))
            .unwrap();
        w.items[coins.0 as usize].count = 51;
        w.perform(Action::Split(coins));
        assert_eq!(w.item(coins).count, 26);
        let other = ItemId(w.items.len() as u32 - 1);
        assert_eq!(w.item(other).count, 25);
        assert_eq!(w.item(other).location, ItemLocation::Container(bag));
        assert!(w.move_to_container(other, bag, {
            let (_, x, y) = w
                .container(bag)
                .items()
                .into_iter()
                .find(|(i, _, _)| *i == coins)
                .unwrap();
            Some((x, y))
        }));
        assert_eq!(w.item(coins).count, 51);
    }

    use crate::entity::ItemId;
}
