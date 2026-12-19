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
    pub pos: GridPos,
    pub facing_right: bool,
    pub equipment: [Option<ItemId>; 8],
    pub character: Character,
    /// Clock time, in ticks, at which this actor may act next.
    pub next_time: u64,
    pub alive: bool,
}

impl Actor {
    pub fn new(kind: ActorKind, pos: GridPos, now: u64) -> Self {
        Self {
            kind,
            pos,
            facing_right: true,
            equipment: [None; 8],
            character: Character::default(),
            next_time: now,
            alive: true,
        }
    }

    pub fn speed(&self) -> u32 {
        self.kind.speed()
    }
}
