//! Everything that takes turns: the looter and the creatures of the barrows.
//!
//! The player and creatures are the same type, held in one arena in
//! [`crate::World`]. The player is always the first actor.

use crate::ai::{Mind, State};
use crate::entity::{EquipSlot, ItemId};
use crate::geom::GridPos;
use crate::rules::Character;
use crate::wound::Health;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ActorId(pub u32);

impl ActorId {
    /// The looter the player controls.
    pub const PLAYER: ActorId = ActorId(0);
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum ActorKind {
    Looter,
    RatPack,
    BoneWalker,
    Shambler,
    GraveBeetle,
    Scavenger,
    Ghoul,
    BogDead,
    CryptSpider,
    NicheLurker,
    RivalLooter,
    GangLeader,
    Wight,
    MourningShade,
    StoneWarden,
    MaskedDead,
    TombCultist,
    UrnSwarm,
    BarrowLord,
    Wraith,
    BoneHeap,
    BloodBound,
    HandOfTheLich,
    LichDragon,
    /// Hired hands, whose rows are in `data/camp.ron`.
    Torchbearer,
    Porter,
    Digger,
    LoreReader,
    ManAtArms,
    /// A looter of this camp who died under the barrows and got up.
    RisenLooter,
    /// The one the Wyrm holds, chained in its hall (`wyrm.rs`). She has
    /// no row among the creatures: nothing hunts her and she strikes at
    /// nothing.
    Princess,
    /// The sorceress herself, come to the last tomb for the Wyrm
    /// (`gathering.rs`). Her numbers are in `data/depths.ron`.
    BloodSorceress,
    /// One of the keepers, come into the deep to hold the hall's mouth.
    Sealkeeper,
    /// A spirit that hurls loose objects in a disturbed cairn.
    Poltergeist,
    /// A wandering corpse on the outer rings of the moor.
    Bogwalker,
    /// The husband of the couple's tomb, waiting for his wife.
    WaitingHusband,
    /// The king of the Carrion Court, got up from his table (`below.rs`).
    GhoulKing,
    /// One of the chamberlain's men, come down behind the looter
    /// (`gate.rs`).
    KingsRider,
    /// The wild animals of the woods (`wildlife.rs`).
    Deer,
    Rabbit,
    Fox,
    Boar,
    /// The dead master of melee, still on guard (`odrun.rs`).
    HalfHand,
    /// Six of the dead with ways of their own (`barrow_dead.rs`).
    BarrowHound,
    BarrowBowman,
    CairnWalker,
    Keener,
    PyreDead,
    Oathman,
    /// More of the wild animals.
    Wolf,
    Bear,
    Elk,
    Grouse,
    Duck,
    /// Somebody's, out at grass.
    Sheep,
}

impl ActorKind {
    /// Every kind with a row in `data/creatures.ron`.
    pub const CREATURES: [ActorKind; 45] = [
        Self::RatPack,
        Self::BoneWalker,
        Self::Shambler,
        Self::GraveBeetle,
        Self::Scavenger,
        Self::Ghoul,
        Self::BogDead,
        Self::CryptSpider,
        Self::NicheLurker,
        Self::RivalLooter,
        Self::GangLeader,
        Self::Wight,
        Self::MourningShade,
        Self::StoneWarden,
        Self::MaskedDead,
        Self::TombCultist,
        Self::UrnSwarm,
        Self::BarrowLord,
        Self::Wraith,
        Self::BoneHeap,
        Self::BloodBound,
        Self::HandOfTheLich,
        Self::LichDragon,
        Self::RisenLooter,
        Self::Poltergeist,
        Self::Bogwalker,
        Self::WaitingHusband,
        Self::GhoulKing,
        Self::Deer,
        Self::Rabbit,
        Self::Fox,
        Self::Boar,
        Self::HalfHand,
        Self::BarrowHound,
        Self::BarrowBowman,
        Self::CairnWalker,
        Self::Keener,
        Self::PyreDead,
        Self::Oathman,
        Self::Wolf,
        Self::Bear,
        Self::Elk,
        Self::Grouse,
        Self::Duck,
        Self::Sheep,
    ];

    /// The kind a theme file or a stamp names, if the roster has it.
    pub fn from_id(id: &str) -> Option<ActorKind> {
        Some(match id {
            "rat_pack" => Self::RatPack,
            "bone_walker" => Self::BoneWalker,
            "shambler" => Self::Shambler,
            "grave_beetle" => Self::GraveBeetle,
            "scavenger" => Self::Scavenger,
            "ghoul" => Self::Ghoul,
            "bog_dead" => Self::BogDead,
            "crypt_spider" => Self::CryptSpider,
            "niche_lurker" => Self::NicheLurker,
            "looter_gang" | "rival_looter" => Self::RivalLooter,
            "gang_leader" => Self::GangLeader,
            "wight" => Self::Wight,
            "mourning_shade" => Self::MourningShade,
            "stone_warden" => Self::StoneWarden,
            "masked_dead" => Self::MaskedDead,
            "tomb_cultist" => Self::TombCultist,
            "urn_swarm" => Self::UrnSwarm,
            "barrow_lord" => Self::BarrowLord,
            "wraith" => Self::Wraith,
            "bone_heap" => Self::BoneHeap,
            "blood_bound" => Self::BloodBound,
            "hand_of_the_lich" => Self::HandOfTheLich,
            "lich_dragon" => Self::LichDragon,
            "risen_looter" => Self::RisenLooter,
            "poltergeist" => Self::Poltergeist,
            "bogwalker" => Self::Bogwalker,
            "waiting_husband" => Self::WaitingHusband,
            "ghoul_king" => Self::GhoulKing,
            "deer" => Self::Deer,
            "rabbit" => Self::Rabbit,
            "fox" => Self::Fox,
            "boar" => Self::Boar,
            "half_hand" => Self::HalfHand,
            "barrow_hound" => Self::BarrowHound,
            "barrow_bowman" => Self::BarrowBowman,
            "cairn_walker" => Self::CairnWalker,
            "keener" => Self::Keener,
            "pyre_dead" => Self::PyreDead,
            "oathman" => Self::Oathman,
            "wolf" => Self::Wolf,
            "bear" => Self::Bear,
            "elk" => Self::Elk,
            "grouse" => Self::Grouse,
            "duck" => Self::Duck,
            "sheep" => Self::Sheep,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Princess => return &crate::depths::words().princess.name,
            Self::BloodSorceress => return &crate::depths::words().end.sorceress.name,
            Self::Sealkeeper => return &crate::depths::words().end.keeper.name,
            Self::KingsRider => return crate::gate::rider_words().0,
            _ => {}
        }
        match (crate::data::data().creature(self), self.trade()) {
            (Some(c), _) => &c.name,
            (None, Some(trade)) => trade.name(),
            (None, None) => "looter",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Princess => return &crate::depths::words().princess.examine,
            Self::BloodSorceress => return &crate::depths::words().end.sorceress.examine,
            Self::Sealkeeper => return &crate::depths::words().end.keeper.examine,
            Self::KingsRider => return crate::gate::rider_words().1,
            _ => {}
        }
        match (crate::data::data().creature(self), self.trade()) {
            (Some(c), _) => &c.description,
            (None, Some(trade)) => &trade.def().description,
            (None, None) => "A grave robber, like you.",
        }
    }

    /// Speed in percent of a looter's pace. An action that costs one turn
    /// takes `100 / speed` turns for this kind.
    pub fn speed(self) -> u32 {
        // She walks at half a looter's pace, barefoot, after a long sleep.
        if self == Self::Princess {
            return 50;
        }
        match self.stats() {
            Some(stats) => 10_000 / stats.pace_x100,
            None => 100,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub kind: ActorKind,
    /// The looter's own name; empty for creatures.
    pub name: String,
    pub pos: GridPos,
    pub facing_right: bool,
    #[serde(with = "crate::clothes::slots")]
    pub equipment: [Option<ItemId>; EquipSlot::COUNT],
    pub character: Character,
    /// Stamina left, out of the character's pool.
    pub stamina: i32,
    /// Progress toward the next point of stamina regained, in thirtieths.
    pub rest: u32,
    /// Clock time, in ticks, at which this actor may act next.
    pub next_time: u64,
    pub alive: bool,
    /// Wounds, for looters.
    pub health: Health,
    /// Wound points taken, for creatures, against the Hits of their kind.
    pub hits_taken: u32,
    /// A creature's state and what it knows.
    pub mind: Mind,
    /// Known for what it is. A dormant bone-walker is a heap of bones
    /// until it moves or a search finds it out.
    pub revealed: bool,
    /// The passive Detection roll against it has been made.
    pub glanced: bool,
    /// Its smell has been remarked on, or it has eaten (the barrow hound).
    pub smelled: bool,
    /// Clock time at which the looter last heard it, so that a run of
    /// steps is one line in the log.
    pub heard_at: u64,
    /// Dread built up underground, for looters.
    pub dread: i32,
    /// Has hold of the looter (shamblers).
    pub grabbing: bool,
    /// Guarding until their next action: +2 Defence.
    pub guarding: bool,
    /// Fumbled an attack: -2 Defence until their next action.
    pub fumbled: bool,
    /// A spear's free strike is still to come this turn.
    pub reach_ready: bool,
    /// Outside the simulation zone: it takes no turns until the looter
    /// comes near or its place is stirred up.
    pub parked: bool,
    /// The looter has had their first sight of it, or of its group.
    pub met: bool,
    /// The mask is on its face (the masked dead), the shield is whole (the
    /// oathman) or the fire is in it (the pyre-dead).
    pub masked: bool,
    /// Clock time at which it is gone of itself (a swarm).
    pub expires: Option<u64>,
    /// Hits over those of its kind (a bone heap that has fed).
    pub extra_hits: u32,
    /// The thread is cut (the blood-bound): alive, and its own again.
    pub freed: bool,
}

impl Actor {
    pub fn new(kind: ActorKind, pos: GridPos, now: u64) -> Self {
        let character = Character::default();
        Self {
            kind,
            name: String::new(),
            pos,
            facing_right: true,
            equipment: [None; EquipSlot::COUNT],
            stamina: character.stamina_pool(),
            rest: 0,
            character,
            health: Health::default(),
            hits_taken: 0,
            mind: Mind::new(kind.rest_state(), pos),
            revealed: kind.rest_state() != State::Dormant,
            glanced: false,
            smelled: false,
            heard_at: 0,
            dread: 0,
            grabbing: false,
            guarding: false,
            fumbled: false,
            reach_ready: false,
            parked: false,
            met: false,
            masked: matches!(
                kind,
                ActorKind::MaskedDead | ActorKind::PyreDead | ActorKind::Oathman
            ),
            expires: None,
            extra_hits: 0,
            freed: false,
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

    /// The stamina pool as it stands: the character's, less what disease
    /// has taken.
    pub fn stamina_max(&self) -> i32 {
        let spores = if self.health.spore_lung {
            crate::roster::SPORE_POOL
        } else {
            0
        };
        let pool = self.character.stamina_pool()
            - self.health.pool_lost
            - self.health.breath_given
            - self.health.drained
            - 2 * self.health.chilled as i32
            - spores;
        // Hunger halves what is left.
        let pool = if self.health.hungry { pool / 2 } else { pool };
        pool.max(2)
    }

    /// Counts rest toward stamina. Standing still is worth six times a
    /// step: one point every 5 turns of rest or every 30 of walking. With
    /// Stamina at 6 (Tireless), rest gives a point every 2 turns.
    pub fn recover(&mut self, turns: u32, resting: bool) {
        let rate = match (resting, self.character.has(crate::perk::Perk::Tireless)) {
            (true, true) => 15,
            (true, false) => 6,
            (false, _) => 1,
        };
        self.rest += turns * rate;
        let pool = self.stamina_max();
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
