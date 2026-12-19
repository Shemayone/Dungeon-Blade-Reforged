//! Everything that takes turns: the looter and the creatures of the barrows.
//!
//! The player and creatures are the same type, held in one arena in
//! [`crate::World`]. The player is always the first actor.

use crate::entity::ItemId;
use crate::geom::GridPos;
use crate::rules::Character;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActorId(pub u32);

impl ActorId {
    /// The looter the player controls.
    pub const PLAYER: ActorId = ActorId(0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActorKind {
    Looter,
    Rat,
}

impl ActorKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Looter => "looter",
            Self::Rat => "rat",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Looter => "A grave robber, like you.",
            Self::Rat => "A lean barrow rat, nosing about for something to gnaw.",
        }
    }

    /// Speed in percent of a looter's pace. An action that costs one turn
    /// takes `100 / speed` turns for this kind.
    pub fn speed(self) -> u32 {
        match self {
            Self::Looter => 100,
            Self::Rat => 125,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub kind: ActorKind,
    /// The looter's own name; empty for creatures.
    pub name: String,
    pub pos: GridPos,
    pub facing_right: bool,
    pub equipment: [Option<ItemId>; 8],
    pub character: Character,
    /// Stamina left, out of the character's pool.
    pub stamina: i32,
    /// Progress toward the next point of stamina regained, in thirtieths.
    pub rest: u32,
    /// Clock time, in ticks, at which this actor may act next.
    pub next_time: u64,
    pub alive: bool,
}

impl Actor {
    pub fn new(kind: ActorKind, pos: GridPos, now: u64) -> Self {
        let character = Character::default();
        Self {
            kind,
            name: String::new(),
            pos,
            facing_right: true,
            equipment: [None; 8],
            stamina: character.stamina_pool(),
            rest: 0,
            character,
            next_time: now,
            alive: true,
        }
    }

    /// Replaces the ratings and starts fresh at full stamina.
    pub fn set_character(&mut self, character: Character) {
        self.stamina = character.stamina_pool();
        self.rest = 0;
        self.character = character;
    }

    /// Counts rest toward stamina. Standing still is worth six times a
    /// step: one point every 5 turns of rest or every 30 of walking. With
    /// Stamina at 6 (Tireless), rest gives a point every 2 turns.
    pub fn recover(&mut self, turns: u32, resting: bool) {
        use crate::rules::Skill;
        let rate = match (resting, self.character.skill(Skill::Stamina) >= 6) {
            (true, true) => 15,
            (true, false) => 6,
            (false, _) => 1,
        };
        self.rest += turns * rate;
        let pool = self.character.stamina_pool();
        while self.rest >= 30 {
            self.rest -= 30;
            if self.stamina < pool {
                self.stamina += 1;
            }
        }
        if self.stamina >= pool {
            self.rest = 0;
        }
    }

    pub fn speed(&self) -> u32 {
        self.kind.speed()
    }
}
