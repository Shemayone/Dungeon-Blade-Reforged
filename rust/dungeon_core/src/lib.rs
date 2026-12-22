//! Engine-independent rules for Dungeon Blade.
//!
//! This crate is a port of the game logic from the original GameMaker
//! project. It knows nothing about Godot, so it can be unit tested with plain
//! `cargo test` and reused by any front end.
//!
//! The original stored every map cell as a packed string/array
//! (`[tile, n_structures, n_items, ids...]`) inside `ds_grid`s. Here each cell
//! is a typed [`map::Cell`], and structures, items and containers live in
//! arenas addressed by small id types.

pub mod action;
pub mod actor;
pub mod after;
pub mod ai;
mod antiquities;
pub mod arcane;
pub mod arcane_rites;
pub mod background;
pub mod band;
pub mod blood;
pub mod brew;
pub mod burglars;
pub mod burials;
pub mod camp;
pub mod camp_walkers;
pub mod campaign;
pub mod carry;
pub mod check;
pub mod codex;
pub mod combat;
pub mod container;
pub mod conversations;
pub mod data;
pub mod deep;
pub mod depths;
pub mod dialogue;
pub mod dig;
pub mod disturbance;
pub mod dread;
pub mod ending;
pub mod entity;
pub mod explore;
pub mod faction;
pub mod field;
pub mod fight;
pub mod follow;
pub mod fov;
pub mod furniture;
pub mod gathering;
pub mod gen;
pub mod geom;
pub mod goods;
pub mod guardian;
pub mod hand;
pub mod haunt;
pub mod hints;
pub mod hire;
pub mod keepers;
pub mod later;
pub mod legacy;
pub mod light;
pub mod liquids;
pub mod loot;
pub mod lord;
pub mod map;
pub mod maze;
pub mod meetings;
pub mod names;
pub mod necro;
pub mod noise;
pub mod pages;
pub mod path;
pub mod perk;
pub mod picture;
pub mod provisions;
pub mod puzzle;
pub mod raids;
pub mod region;
pub mod restock;
pub mod rings;
pub mod rite;
pub mod ritual;
pub mod ritual_kit;
pub mod rng;
pub mod road;
pub mod roster;
pub mod rules;
pub mod rumour;
pub mod save;
pub mod schedule;
mod secrets;
pub mod settlement;
pub mod silver;
pub mod sim;
pub mod snare;
pub mod spells;
pub mod spirit;
pub mod spread;
pub mod stamp;
pub mod steal;
pub mod story;
mod summons;
pub mod task;
pub mod testament;
pub mod text;
pub mod threads;
pub mod tile;
pub mod tomb;
pub mod tools;
pub mod trade;
pub mod trap;
pub mod travel;
pub mod tutorial;
pub mod validate;
pub mod varashi;
pub mod voices;
mod wander;
pub mod ways;
pub mod wight;
pub mod world;
pub mod wound;
pub mod wyrm;

pub use action::{Action, ItemDest};
pub use actor::{Actor, ActorId, ActorKind};
pub use ai::{Heard, Mind, State};
pub use background::{Background, KitPlace};
pub use camp::{Building, Deal, Lodging, Offer, Prop, Rating, Revel, RumourTier, Stage, Trader};
pub use camp_walkers::CampWalker;
pub use carry::{stones, Burden};
pub use check::{CheckResult, Difficulty, Modifier};
pub use combat::{AttackRoll, CreatureStats, WeaponStats};
pub use container::{Container, ContainerId};
pub use entity::{
    Condition, Dressing, EquipSlot, GemKind, Item, ItemCategory, ItemId, ItemKind, ItemLocation,
    Make, Material, OpenState, Quality, Scenery, Structure, StructureId, StructureKind, Stuck,
};
pub use faction::{Approach, Band, Gang, Mood, ParleyOffer, ParleyView, Standing};
pub use field::{FieldParams, MoundInfo};
pub use fight::{Blow, DeathReport};
pub use gen::MoundState;
pub use geom::{Dir8, GridPos};
pub use haunt::{Said, Whisperer};
pub use hire::{Hand, Hire, Lot, Order, OrderRow, Trade};
pub use light::{DayPhase, Sight};
pub use loot::{Burial, Find, Rank, TombState};
pub use map::{Cell, Level, MAP_HEIGHT, MAP_WIDTH};
pub use maze::{District, Gate, GateKind};
pub use noise::{Distance, Sound};
pub use restock::{restock_table, Change, Outcome, Rival, Room, Tally};
pub use rules::{Attribute, Character, Skill};
pub use task::{Job, JobSpec, Pace, Task, TaskProgress};
pub use tile::Tile;
pub use trap::{Cloud, Trap, TrapKind};
pub use world::{Event, Interaction, InteractionTarget, MoveOutcome, World};
pub use wound::{Health, Location, Severity, Wound};
