//! Saving and loading.
//!
//! A save is a folder. `world.sav` holds the whole world as it stands:
//! looters dig, break and carry things off, so nothing is rebuilt from a
//! seed. `bones.sav` lists the looters who died there. Every file starts
//! with the same short header, which can be read without the rest, then
//! the body: the state in a compact binary form, compressed.
//!
//! Files are written to a temporary name and renamed into place, so a
//! crash never leaves half a save.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::action::Action;
use crate::light;
use crate::tutorial::Tutorial;
use crate::world::World;

/// The shape of the saved state. Every change to a saved type raises
/// this and adds a step to [`MIGRATIONS`].
pub const VERSION: u32 = 95;
/// Clothes go on in layers from here on, and a looter has a look (`look.rs`).
/// The slots themselves say in what form they were written (`clothes::slots`).
const LAYERS: u32 = 92;
/// Turns between saves made while playing.
pub const AUTOSAVE_TURNS: u64 = 300;

const MAGIC: [u8; 4] = *b"DBLD";
const WORLD_FILE: &str = "world.sav";
const BONES_FILE: &str = "bones.sav";
const REPLAY_FILE: &str = "session.replay";

/// A step from one version to the next: the old body in, the new out.
type Migration = fn(&[u8]) -> Result<Vec<u8>, String>;

/// One step for each version that has been left behind, oldest first:
/// `MIGRATIONS[0]` turns version 1 into version 2.
///
/// Version 48 is the first released one (0.8). From it on no step may
/// refuse a save: players hold them. `tests/saves.rs` loads the save kept
/// for every release (`tests/saves/<release>/`) and plays a turn on it.
const MIGRATIONS: &[Migration] = &[
    before_the_camp,
    before_the_field,
    before_the_maze,
    before_the_sleepers,
    before_the_gates,
    before_the_marks,
    before_the_roster,
    before_the_dread,
    before_the_whisperers,
    before_the_gangs,
    before_the_restock,
    before_the_bands,
    before_the_hired,
    before_the_deep,
    before_the_lords,
    before_the_pictures,
    before_the_hands,
    before_the_rites,
    before_the_brewing,
    before_the_pots,
    before_the_puzzles,
    before_the_names,
    before_the_testaments,
    before_the_snares,
    before_the_region,
    before_the_heirs,
    before_the_old_hands,
    before_the_tombs,
    before_the_larder,
    before_the_story,
    before_her_errands,
    before_the_keepers,
    before_the_threads,
    before_the_pages,
    before_the_spread,
    before_the_last_level,
    before_the_wyrm,
    before_the_ways,
    before_the_princess,
    before_the_gathering,
    before_the_ending,
    before_the_lands_beyond,
    before_the_grubstake,
    before_the_perks,
    before_the_later_rites,
    before_forgiving,
    before_the_hints,
    before_the_market,
    before_dialogue,
    before_conversations,
    before_dealings,
    before_voices,
    before_shares,
    before_coin_tallies,
    before_guests,
    before_goods,
    before_meetings,
    before_raids,
    before_burial_profiles,
    before_cairn_disturbance,
    before_schools,
    before_rituals,
    before_alehouse,
    before_recovery,
    before_treatment,
    before_leads,
    before_the_cups,
    before_the_blade,
    before_the_people_below,
    before_the_gate,
    before_the_riddles,
    before_the_country,
    before_the_open_ground,
    before_the_surroundings,
    before_the_wild_animals,
    before_the_wayside,
    before_the_village,
    before_the_fray,
    before_the_landmarks,
    before_the_jobs,
    before_the_trainers,
    before_the_remains,
    before_the_kept_houses,
    before_the_master,
    before_the_campfires,
    before_the_dog,
    before_the_horses,
    before_the_engines,
    before_the_palisade_in_parts,
    before_the_diggers_on_the_moor,
    before_the_layers,
    before_the_potions,
    before_the_country_lesson,
    before_the_crews,
];

// Field rosters are appended at the world boundary, before replay actions.
// Residents of a pre-existing field take their names from its saved gangs.
fn before_the_crews(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// The country lesson and the action that records it were appended to
// their enums. The existing lessons and replay actions keep their numbers.
fn before_the_country_lesson(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// What the looter knows of potions is appended. No vessel was made before.
fn before_the_potions(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// What the burglars out on a field have done on this visit is appended.
fn before_the_diggers_on_the_moor(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// How far the palisade has got is appended. A camp pitched on the old map is
// pitched again on the new one once the world is read.
fn before_the_palisade_in_parts(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_the_layers(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// The traps that go on working are appended, and the burials nothing marks:
// ground made before has none. New kinds stand at the end of their lists.
fn before_the_engines(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// The looter's horses and mules are appended: nobody has any yet. New kinds
// stand at the end of their lists.
fn before_the_horses(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// The looter's dog is appended, and the paths a household treads: nobody
// has one yet, and ground walked before keeps its turf. New kinds stand at the
// end of their lists.
fn before_the_dog(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Living out in the open country is appended: nobody has picked or lit
// anything yet. New kinds stand at the end of their lists.
fn before_the_campfires(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// A creature, a speaker and one of the named dead are appended.
// restore_world_tail adds a camp where nobody has spoken of the master.
fn before_the_master(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Whose bones lie where is appended. Fields made before then have no
// Bronze Age cairns, and their dead follow from the seed like any others.
fn before_the_remains(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Kinds of structure are appended. restore_world_tail adds a village that
// has asked for nothing and heard nothing.
fn before_the_jobs(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// What a looter's lessons depend on is appended. Unspent development
// points are turned into silver once the world is read.
fn before_the_trainers(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// What the looter knows of the kept houses is appended: nothing yet. The
// ground of one is made when somebody next walks there.
fn before_the_kept_houses(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// What the looter knows of the stone circle and the tower is appended:
// nothing yet. Both are raised when somebody next walks there.
fn before_the_landmarks(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// A place on the body is appended. restore_world_tail adds a fight in
// which nothing has been maimed and no move shown.
fn before_the_fray(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Kinds of actor, item, structure, sound, recipe and interaction are
// appended. restore_world_tail adds ground that has no herds yet: they
// come with the next step a looter takes on it.
fn before_the_wild_animals(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Two kinds of tile and a kind of cover are appended. restore_world_tail
// adds a looter who has set foot on none of the open country.
fn before_the_open_ground(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Fields made until now have nothing round them. restore_world_tail says so.
fn before_the_surroundings(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Kinds of scenery, item, recipe and action are appended.
// restore_world_tail adds ground where nothing has been sown and a looter
// who knows of no lone tomb.
fn before_the_wayside(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Traders, speakers, deals and topics of the village are appended.
// restore_world_tail adds a looter nobody there has met.
fn before_the_village(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Topics, portraits and actions are appended. restore_world_tail adds a
// looter who is not out in the country and has seen none of it.
fn before_the_country(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Speakers, topics and portraits are appended. restore_world_tail adds a
// Wyrm that nobody has spoken with.
fn before_the_riddles(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Kinds of actor, item, structure, topic, interaction and speaker are
// appended. restore_world_tail adds a camp that has asked no questions.
fn before_the_gate(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Kinds of actor, item, structure, topic and interaction are appended.
// restore_world_tail adds a country whose maze nobody has been met in.
fn before_the_people_below(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Items, topics, interactions and actions are appended.
// restore_world_tail adds a country where no piece has been found.
fn before_the_blade(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Items, spells and actions are appended. restore_world_tail adds a camp
// that has never seen a cup.
fn before_the_cups(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// New kinds of actor, item, structure, topic and action are appended.
// restore_world_tail adds the camp with nothing asked of it.
fn before_leads(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// The existing clocks gain new rules after reading the wounds and saved
// time. restore_world_tail inserts the field's empty expedition record.
fn before_treatment(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Only worlds and replay starts gain the timer list. Insert it with
// restore_world_tail, then start the clocks from the saved time.
fn before_recovery(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// New item kinds and keeper orders are appended. Old skins contain water
// and old meals retain their action ID, so no existing payload changes.
fn before_alehouse(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// restore_world_tail appends the empty kit and bindings to worlds and replay starts.
fn before_rituals(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Only worlds gain this record. restore_world_tail inserts it after the
// burial profiles, before any actions in an older replay.
fn before_cairn_disturbance(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Magic is appended by restore_world_tail, leaving other save file types alone.
fn before_schools(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Only the world tail changes. Leave older graves exactly as they were
// and insert the empty profile list before any replay actions below.
fn before_burial_profiles(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Field reports belong to each world, including the start of a replay.
// The shared file envelope also holds bones and cannot append them here.
fn before_raids(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Only worlds gain a tail. Replays embed the world before the action list.
fn before_dealings(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Only the replay gains variants (Confide and a walker target). Old
// discriminants keep their positions and the world has the same layout.
fn before_conversations(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Reply was appended to the replay action enum. Outcomes use ordinary
// journal entries, so older worlds and action streams need no rewriting.
fn before_dialogue(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Two variants were appended to Trader. Existing discriminants and all
// payload layouts are unchanged. Their pitches come with the new map.
fn before_the_market(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Version 47 kept no record of the first expedition's words. The record
// is added at the end of a world as it is decoded (nothing said yet).
fn before_the_hints(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Version 46 had no word of whether a world forgives. The flag is added
// at the end of a world as it is decoded (false), and at the end of the
// header as it is read.
fn before_forgiving(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Version 45 had no record of the later rites. The record is added at
// the end of a world as it is decoded, as the perks' was.
fn before_the_later_rites(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Version 44 had no record of what the perks count. Like the
// settlement before it, the record is added at the end of a world as it
// is decoded, so that bones and replays are left as they were.
fn before_the_perks(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Version 43 left the bones format intact. Only world payloads have
// a trailing Settlement record and require the new camp geometry.
fn before_the_grubstake(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

/// Version 1 was the build without a camp, which no one outside played.
/// Its worlds have no camp to come home to and are not brought forward.
fn before_the_camp(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the camp was built, and cannot be continued".to_string())
}

/// Version 2 was played on the practice field only, before fields were
/// generated. Nobody outside played it either.
fn before_the_field(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the barrow fields were generated, and cannot be continued".to_string())
}

fn before_the_maze(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before there was a maze under the barrows, and cannot be continued"
            .to_string(),
    )
}

/// Version 4 kept every creature of the field on the clock. Its worlds
/// do not say who is parked, nor how far each district lies from the
/// trail, and are not brought forward.
fn before_the_sleepers(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the far districts learned to sleep, and cannot be continued"
            .to_string(),
    )
}

/// Version 5 had a door or an arch between districts and nothing else.
/// Its worlds do not say what stands in each way and are not brought
/// forward.
fn before_the_gates(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the ways between districts had their gates, and cannot be continued"
            .to_string(),
    )
}

/// Version 6 kept no chalk marks, notes or walk in hand. Its worlds are
/// not brought forward.
fn before_the_marks(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before looters kept marks on their maps, and cannot be continued".to_string())
}

/// Version 7 knew three kinds of creature and none that lay in wait.
/// Its worlds are not brought forward.
fn before_the_roster(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the rest of the dead were counted, and cannot be continued".to_string())
}

/// Version 8 had no nerve to lose and no dead that kept count of their
/// goods. Its worlds are not brought forward.
fn before_the_dread(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the dead kept count of their goods, and cannot be continued"
            .to_string(),
    )
}

/// Version 9 had no ghosts that follow, and its notable pieces did not
/// remember their tombs. Its worlds are not brought forward.
fn before_the_whisperers(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the dead learned to follow, and cannot be continued".to_string())
}

/// Version 10 had no gangs of the living under the earth. Its worlds
/// are not brought forward.
fn before_the_gangs(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the living dug beside the dead, and cannot be continued".to_string())
}

/// Version 11 kept no record of its rooms, so nothing could change
/// behind the looter's back. Its worlds are not brought forward.
fn before_the_restock(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the field went on without you, and cannot be continued".to_string())
}

/// Version 12 knew the living under the earth only as looter gangs.
/// Its worlds are not brought forward.
fn before_the_bands(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the cult lit its candles, and cannot be continued".to_string())
}

/// Version 13 had a hiring post with nobody at it. Its worlds are not
/// brought forward.
fn before_the_hired(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before anyone would hire on, and cannot be continued".to_string())
}

/// Version 14 had shamblers standing in for the wraith, the bone heap
/// and the blood-bound. Its worlds are not brought forward.
fn before_the_deep(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the deep dead had their own shapes, and cannot be continued"
            .to_string(),
    )
}

/// Version 15 had a shambler on every high seat. Its worlds are not
/// brought forward.
fn before_the_lords(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the barrow lords had names, and cannot be continued".to_string())
}

/// Version 16 did not say which chambers are drawn from one picture.
/// Its worlds are not brought forward.
fn before_the_pictures(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the old builders' chambers were drawn, and cannot be continued"
            .to_string(),
    )
}

/// Version 17 had a bone-walker standing in for each hand of the lich.
/// Its worlds are not brought forward.
fn before_the_hands(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before the hands of the lich took command, and cannot be continued"
            .to_string(),
    )
}

/// Version 18 had scrolls with nothing written on them and no place
/// for marks. Its worlds are not brought forward.
fn before_the_rites(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the rites could be learned, and cannot be continued".to_string())
}

/// Version 19 had no ingredients, no batch half made and no bright
/// oil in a lamp. Its worlds are not brought forward.
fn before_the_brewing(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before anything could be brewed, and cannot be continued".to_string())
}

/// Version 20 had no fire, smoke, salt or alarm line on the floor and
/// no venom on a blade. Its worlds are not brought forward.
fn before_the_pots(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before a pot could be thrown, and cannot be continued".to_string())
}

/// Version 21 had no vault that opens to an answer and no parts of one
/// about its districts. Its worlds are not brought forward.
fn before_the_puzzles(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the vaults had their puzzles, and cannot be continued".to_string())
}

/// Version 22 had three kinds of puzzle: no statues on drums, no
/// plinth that weighs its treasure and no seal set to a name. Its
/// worlds are not brought forward.
fn before_the_names(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the seals had names, and cannot be continued".to_string())
}

/// Version 23 had testaments that could only be sold, and no journal.
/// Its worlds are not brought forward.
fn before_the_testaments(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the testaments could be read, and cannot be continued".to_string())
}

/// Version 24 had no rooms that flood and no traps set again. Its
/// worlds are not brought forward.
fn before_the_snares(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the last of the traps were built, and cannot be continued".to_string())
}

/// Version 25 had one field and no others to walk to. Its worlds are
/// not brought forward.
fn before_the_region(_: &[u8]) -> Result<Vec<u8>, String> {
    Err(
        "it was made before there were other fields to walk to, and cannot be continued"
            .to_string(),
    )
}

/// Version 26 ended with its looter. Its worlds are not brought
/// forward.
fn before_the_heirs(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before one looter could follow another, and cannot be continued".to_string())
}

/// Version 27 knew one kind of rumour and no looter who had retired.
/// Its worlds are not brought forward.
fn before_the_old_hands(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the camp had old hands to ask, and cannot be continued".to_string())
}

/// Version 28 had no tombs made by hand. Its worlds are not brought
/// forward.
fn before_the_tombs(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the hand-made tombs were laid, and cannot be continued".to_string())
}

/// Version 29 kept no count of food and water. Its worlds are not
/// brought forward.
fn before_the_larder(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before food and water were counted, and cannot be continued".to_string())
}

fn before_the_story(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the story was told, and cannot be continued".to_string())
}

/// Version 31 marked no goods as promised to her and knew none of her
/// rites. Its worlds are not brought forward.
fn before_her_errands(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before her later errands, and cannot be continued".to_string())
}

/// Version 32 had no Sealkeepers. Its worlds are not brought forward.
fn before_the_keepers(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the Sealkeepers came, and cannot be continued".to_string())
}

/// Version 33 kept no threads of lore and had no letters to carry. Its
/// worlds are not brought forward.
fn before_the_threads(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the threads of lore, and cannot be continued".to_string())
}

/// Version 34 kept no creature journal. Its worlds are not brought
/// forward.
fn before_the_pages(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the creature journal, and cannot be continued".to_string())
}

/// Version 35 kept no spread of the dead and did not settle which hand
/// of the lich each maze field holds. Its worlds are not brought forward.
fn before_the_spread(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the spread of the dead, and cannot be continued".to_string())
}

/// Version 36 had no deep under the deep field. Its worlds are not
/// brought forward.
fn before_the_last_level(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the deep was dug, and cannot be continued".to_string())
}

/// Version 37 had a Wyrm with no powers and no princess in its hall. Its
/// worlds are not brought forward.
fn before_the_wyrm(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the Wyrm woke, and cannot be continued".to_string())
}

/// Version 38 had no marked pillars or anchors in the Wyrm's hall and
/// kept no end of the Wyrm. Its worlds are not brought forward.
fn before_the_ways(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the ways past the Wyrm, and cannot be continued".to_string())
}

/// Version 41 had no doom clock and no ending. Its worlds are not
/// brought forward.
fn before_the_ending(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the story could end, and cannot be continued".to_string())
}

/// Version 42 had no world after the ending and no fields beyond the far
/// ring. Its worlds are not brought forward.
fn before_the_lands_beyond(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the world went on after the end, and cannot be continued".to_string())
}

/// Version 40 had no one come to the end: no hands of the lich from the
/// other fields, no sorceress, no keepers. Its worlds are not brought
/// forward.
fn before_the_gathering(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before anyone else came to the end, and cannot be continued".to_string())
}

/// Version 39 kept the princess in chains with nothing to strike them
/// off, and knew nothing of her road home. Its worlds are not brought
/// forward.
fn before_the_princess(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("it was made before the princess could be carried out, and cannot be continued".to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// There is nothing saved there.
    Missing,
    Io(String),
    /// Not a save, or a damaged one.
    Corrupt(String),
    /// Written by a newer build than this one.
    Newer {
        found: u32,
        known: u32,
    },
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "There is no saved game."),
            Self::Io(e) => write!(f, "The save could not be read or written: {e}."),
            // A save from an older build is whole, only too old.
            Self::Corrupt(e) if e.starts_with("it was made before") => {
                write!(f, "The save is too old: {e}.")
            }
            Self::Corrupt(e) => write!(f, "The save is damaged: {e}."),
            Self::Newer { found, known } => write!(
                f,
                "This save was made by a newer build of the game (save version {found}, this build reads up to {known})."
            ),
        }
    }
}

impl From<std::io::Error> for SaveError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::NotFound {
            Self::Missing
        } else {
            Self::Io(e.to_string())
        }
    }
}

/// What a save says about itself before it is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    pub version: u32,
    /// Fingerprint of the data files the save was made with.
    pub data_hash: u64,
    pub looter: String,
    pub turn: u64,
    /// Days since the looter set out, counted from 1.
    pub day: u32,
    /// What killed the looter, if they are dead.
    pub dead_of: Option<String>,
    /// A forgiving world (decision 9.5). Absent before version 47.
    pub forgiving: bool,
}

/// The header as it was written before version 47.
#[derive(Deserialize)]
struct HeaderBefore47 {
    version: u32,
    data_hash: u64,
    looter: String,
    turn: u64,
    day: u32,
    dead_of: Option<String>,
}

impl Header {
    pub fn of(world: &World) -> Header {
        let turn = world.turn();
        Header {
            version: VERSION,
            data_hash: crate::data::data().hash,
            looter: world.player().name.clone(),
            turn,
            day: (turn / (light::DAY_TURNS + light::NIGHT_TURNS)) as u32 + 1,
            dead_of: world.death().map(|d| d.cause.clone()),
            forgiving: world.forgiving(),
        }
    }

    /// A fall in a forgiving world is saved before the player sees the
    /// rescue screen. Closing the game there must not turn it into death.
    pub fn can_continue(&self) -> bool {
        self.dead_of.is_none() || self.forgiving
    }

    /// One line for the menu.
    pub fn line(&self) -> String {
        if self.forgiving && self.dead_of.is_some() {
            return crate::hints::words()
                .death
                .pending
                .replace("{name}", &self.looter);
        }
        let line = match &self.dead_of {
            Some(cause) => format!(
                "{}, dead on day {}, {}: {}",
                self.looter,
                self.day,
                crate::road::time_of_day(self.turn),
                cause
            ),
            None => format!("{}, {}", self.looter, crate::road::clock(self.turn)),
        };
        if self.forgiving {
            format!("{line} (a forgiving world)")
        } else {
            line
        }
    }
}

/// A looter who did not come back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bones {
    pub name: String,
    pub cause: String,
    pub turn: u64,
    pub day: u32,
    /// Where they fell: level, x, y.
    pub place: (u32, i32, i32),
    /// What they carried, by name.
    pub carried: Vec<String>,
}

/// A session from its first moment: the world as it began and every
/// action taken since. Playing it again gives the same world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Replay {
    pub start: World,
    pub actions: Vec<Action>,
}

impl Replay {
    pub fn new(start: &World) -> Replay {
        Replay {
            start: start.clone(),
            actions: Vec::new(),
        }
    }

    /// The world after every action has been taken again.
    pub fn run(&self) -> World {
        let mut world = self.start.clone();
        for action in &self.actions {
            world.perform(*action);
        }
        world
    }
}

fn encode<T: Serialize>(header: &Header, body: &T) -> Result<Vec<u8>, SaveError> {
    let raw = postcard::to_allocvec(body).map_err(|e| SaveError::Io(e.to_string()))?;
    pack(header, &raw)
}

fn pack(header: &Header, raw: &[u8]) -> Result<Vec<u8>, SaveError> {
    let head = postcard::to_allocvec(header).map_err(|e| SaveError::Io(e.to_string()))?;
    let packed = miniz_oxide::deflate::compress_to_vec(raw, 6);
    let mut out = Vec::with_capacity(packed.len() + head.len() + 16);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&header.version.to_le_bytes());
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(&packed);
    Ok(out)
}

/// Splits a file into its header and its still-packed body.
fn split(bytes: &[u8]) -> Result<(Header, &[u8]), SaveError> {
    let corrupt = |why: &str| SaveError::Corrupt(why.to_string());
    if bytes.len() < 12 || bytes[..4] != MAGIC {
        return Err(corrupt("it is not a Dungeon Blade save"));
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if version > VERSION {
        return Err(SaveError::Newer {
            found: version,
            known: VERSION,
        });
    }
    if version == 0 {
        return Err(corrupt("it has no version"));
    }
    let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let end = 12usize
        .checked_add(len)
        .filter(|e| *e <= bytes.len())
        .ok_or_else(|| corrupt("the header is cut short"))?;
    let raw = &bytes[12..end];
    let header: Header = if version < 47 {
        let old: HeaderBefore47 =
            postcard::from_bytes(raw).map_err(|_| corrupt("the header cannot be read"))?;
        Header {
            version: old.version,
            data_hash: old.data_hash,
            looter: old.looter,
            turn: old.turn,
            day: old.day,
            dead_of: old.dead_of,
            forgiving: false,
        }
    } else {
        postcard::from_bytes(raw).map_err(|_| corrupt("the header cannot be read"))?
    };
    Ok((header, &bytes[end..]))
}

/// Brings a body written at `from` up to the newest shape.
fn upgrade(mut body: Vec<u8>, from: u32, steps: &[Migration]) -> Result<Vec<u8>, SaveError> {
    for step in steps.iter().skip(from as usize - 1) {
        body = step(&body).map_err(SaveError::Corrupt)?;
    }
    Ok(body)
}

fn unpack(bytes: &[u8]) -> Result<(Header, Vec<u8>), SaveError> {
    let (header, packed) = split(bytes)?;
    let raw = miniz_oxide::inflate::decompress_to_vec(packed)
        .map_err(|_| SaveError::Corrupt("the body cannot be unpacked".to_string()))?;
    let raw = upgrade(raw, header.version, MIGRATIONS)?;
    Ok((header, raw))
}

fn decode_world(bytes: &[u8]) -> Result<World, SaveError> {
    decode_world_from(bytes, None)
}

fn decode_world_from(bytes: &[u8], dir: Option<&Path>) -> Result<World, SaveError> {
    let (header, mut raw) = unpack(bytes)?;
    if header.version == 43 {
        // Postcard serializes structs in declaration order. The rest
        // of the version 43 World is byte-for-byte unchanged.
        raw.extend(
            postcard::to_allocvec(&crate::settlement::Settlement::default())
                .map_err(|e| SaveError::Corrupt(e.to_string()))?,
        );
    }
    if header.version <= 44 {
        // The perks' record ends the world from version 45 on.
        raw.extend(
            postcard::to_allocvec(&crate::perk::PerkState::default())
                .map_err(|e| SaveError::Corrupt(e.to_string()))?,
        );
    }
    if header.version <= 45 {
        // The later rites' record ends the world from version 46 on.
        raw.extend(
            postcard::to_allocvec(&crate::later::Later::default())
                .map_err(|e| SaveError::Corrupt(e.to_string()))?,
        );
    }
    if header.version <= 46 {
        // Whether the world forgives ends it from version 47 on.
        raw.extend(postcard::to_allocvec(&false).map_err(|e| SaveError::Corrupt(e.to_string()))?);
    }
    if header.version <= 47 {
        // What the first expedition has said ends it from version 48 on.
        raw.extend(
            postcard::to_allocvec(&crate::hints::Hints::default())
                .map_err(|e| SaveError::Corrupt(e.to_string()))?,
        );
    }
    restore_world_tail(&mut raw, header.version, false)?;
    let mut world: World = postcard::from_bytes(&raw)
        .map_err(|_| SaveError::Corrupt("the world cannot be read".into()))?;
    if header.version == 43 {
        world.expand_camp().map_err(SaveError::Corrupt)?
    } else if header.version < 90 && world.camp_is_old() {
        world.rebuild_camp().map_err(SaveError::Corrupt)?;
        world.adopt_palisade();
    }
    if header.version < LAYERS {
        world.sort_layers();
        world.looks.own = crate::look::Look::of(world.background());
    }
    if header.version < 53 {
        world.restore_voice();
    }
    restore_invitation(&mut world, header.version, dir);
    world.refresh_mood();
    if header.version < 66 {
        world.restore_treatment(header.version);
    }
    if header.version < 78 {
        build_the_village(&mut world);
    }
    if header.version < 82 {
        world.redeem_points();
    }
    world.odrun_breath();
    world.clear_first_cairn_signs();
    if header.version < 95 {
        world.restore_crews();
    }
    Ok(world)
}

// Before 56 the guide did not exist. In 56 and 57, a migrated game and
// a refusal both said Off. If there is no record of an answer, offer once.
// The pending state follows the traveller until they get back to camp.
fn restore_invitation(world: &mut World, version: u32, dir: Option<&Path>) {
    if version >= 58 || world.region().is_none() || world.guests.tutorial != Tutorial::Off {
        return;
    }
    if version >= 56 && dir.is_some_and(|dir| recorded_refusal(dir, world)) {
        return;
    }
    world.guests.tutorial = Tutorial::Offer;
}

// A debug build can still have the session in which the player declined.
// Check the evidence without running the replay. A stale, unreadable or
// missing optional file must never prevent loading a world.
fn recorded_refusal(dir: &Path, world: &World) -> bool {
    let Ok(bytes) = fs::read(dir.join(REPLAY_FILE)) else {
        return false;
    };
    let Ok((header, _)) = split(&bytes) else {
        return false;
    };
    if !(56..=57).contains(&header.version)
        || header.turn > world.turn()
        || header.looter != world.player().name
    {
        return false;
    }
    let Ok(replay) = read_replay(&bytes, header.version) else {
        return false;
    };
    replay.start.region().map(|r| r.seed) == world.region().map(|r| r.seed)
        && replay.start.guests.tutorial == Tutorial::Offer
        && replay
            .actions
            .contains(&Action::AnswerGuide(crate::tutorial::Choice::Refuse))
}

fn decode<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<(Header, T), SaveError> {
    let (header, raw) = unpack(bytes)?;
    let body = postcard::from_bytes(&raw)
        .map_err(|_| SaveError::Corrupt("the body cannot be read".to_string()))?;
    Ok((header, body))
}

/// Writes to a temporary file, flushes it, then renames it over the old
/// one.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = PathBuf::from(path);
    tmp.set_extension("tmp");
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Saves the world into the folder.
pub fn save(dir: &Path, world: &World) -> Result<(), SaveError> {
    let bytes = encode(&Header::of(world), world)?;
    write_atomic(&dir.join(WORLD_FILE), &bytes)
}

/// Loads the world saved in the folder.
pub fn load(dir: &Path) -> Result<World, SaveError> {
    let bytes = fs::read(dir.join(WORLD_FILE))?;
    decode_world_from(&bytes, Some(dir))
}

/// Reads only what the save says about itself.
pub fn peek(dir: &Path) -> Result<Header, SaveError> {
    let bytes = fs::read(dir.join(WORLD_FILE))?;
    split(&bytes).map(|(h, _)| h)
}

/// The looters who died in this world, oldest first.
pub fn bones(dir: &Path) -> Result<Vec<Bones>, SaveError> {
    match fs::read(dir.join(BONES_FILE)) {
        Ok(bytes) => decode::<Vec<Bones>>(&bytes).map(|(_, b)| b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.into()),
    }
}

/// The words that end the cause of a fall in a forgiving world, on the
/// list of the fallen: the looter woke in camp and lives on.
pub const SPARED: &str = " Woke in camp: a forgiving world.";

/// Saves a dead looter's world at once and adds them to the bones, so
/// that death cannot be undone by closing the game. Does nothing for the
/// living, and nothing the second time.
pub fn record_death(dir: &Path, world: &World) -> Result<(), SaveError> {
    let Some(report) = world.death() else {
        return Ok(());
    };
    save(dir, world)?;
    let header = Header::of(world);
    let player = world.player();
    let entry = Bones {
        name: player.name.clone(),
        cause: if world.forgiving() {
            format!("{}.{SPARED}", report.cause.trim_end_matches('.'))
        } else {
            report.cause.clone()
        },
        turn: report.turn,
        day: header.day,
        place: (player.pos.level as u32, player.pos.x, player.pos.y),
        carried: world
            .carried_items()
            .into_iter()
            .map(|i| world.item(i).display_name())
            .collect(),
    };
    let mut all = bones(dir)?;
    if all
        .iter()
        .any(|b| b.name == entry.name && b.turn == entry.turn)
    {
        return Ok(());
    }
    all.push(entry);
    let bytes = encode(&header, &all)?;
    write_atomic(&dir.join(BONES_FILE), &bytes)
}

/// Removes the saved world and the fields kept beside it, keeping the
/// bones.
pub fn forget(dir: &Path) -> Result<(), SaveError> {
    let mut files = vec![dir.join(WORLD_FILE)];
    // Every field, the lands beyond and the open country among them.
    if let Ok(all) = fs::read_dir(dir) {
        files.extend(all.flatten().map(|e| e.path()).filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("field_") && name.ends_with(".sav")
        }));
    }
    for file in files {
        match fs::remove_file(file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

fn field_file(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("field_{slot:02}.sav"))
}

/// The fields the looter is not in, each in a file of its own beside
/// the save. The field they stand in is `world.sav`.
pub struct FieldShelf {
    pub dir: PathBuf,
}

impl FieldShelf {
    pub fn new(dir: &Path) -> FieldShelf {
        FieldShelf {
            dir: dir.to_path_buf(),
        }
    }

    /// The size of each kept field's file, by slot.
    pub fn sizes(&self) -> Vec<(usize, u64)> {
        (0..crate::region::rules().fields())
            .filter_map(|n| {
                fs::metadata(field_file(&self.dir, n))
                    .ok()
                    .map(|m| (n, m.len()))
            })
            .collect()
    }
}

impl crate::region::Shelf for FieldShelf {
    fn put(&mut self, slot: usize, world: &World) -> Result<(), String> {
        let bytes = encode(&Header::of(world), world).map_err(|e| e.to_string())?;
        write_atomic(&field_file(&self.dir, slot), &bytes).map_err(|e| e.to_string())
    }

    fn take(&mut self, slot: usize) -> Result<Option<World>, String> {
        match fs::read(field_file(&self.dir, slot)) {
            Ok(bytes) => decode_world(&bytes).map(Some).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(SaveError::from(e).to_string()),
        }
    }
}

/// Writes a session's replay beside the save.
pub fn save_replay(dir: &Path, replay: &Replay) -> Result<(), SaveError> {
    let bytes = encode(&Header::of(&replay.start), replay)?;
    write_atomic(&dir.join(REPLAY_FILE), &bytes)
}

fn before_coin_tallies(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_guests(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_goods(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_meetings(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_shares(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

fn before_voices(body: &[u8]) -> Result<Vec<u8>, String> {
    Ok(body.to_vec())
}

// Worlds end at the last saved field. Replays continue immediately with
// the action count. Read the common prefix once to locate the first tail
// field, then skip only the fields that the recorded version actually wrote.
fn restore_world_tail(raw: &mut Vec<u8>, version: u32, replay: bool) -> Result<(), SaveError> {
    if version >= VERSION {
        return Ok(());
    }
    let corrupt = |_| SaveError::Corrupt("the replay cannot be read".into());
    let mut remaining = if replay {
        type Prefix = World<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >;
        postcard::take_from_bytes::<Prefix>(raw).map_err(corrupt)?.1
    } else {
        &[][..]
    };
    let mut missing = Vec::new();
    macro_rules! field {
        ($since:literal, $kind:ty) => {
            if version < $since {
                missing.extend(
                    postcard::to_allocvec(&<$kind>::default())
                        .map_err(|e| SaveError::Corrupt(e.to_string()))?,
                );
            } else if replay {
                remaining = postcard::take_from_bytes::<$kind>(remaining)
                    .map_err(corrupt)?
                    .1;
            }
        };
    }
    field!(52, crate::burglars::Dealings);
    field!(53, crate::voices::Voices);
    field!(54, std::collections::BTreeMap<usize, u32>);
    field!(55, crate::silver::Ledger);
    field!(56, crate::world::CampGuests);
    field!(57, crate::goods::Goods);
    field!(58, crate::world::Personal);
    field!(59, crate::raids::Reports);
    field!(59, Vec<crate::GridPos>);
    field!(59, Option<(crate::GridPos, u32)>);
    field!(60, Vec<crate::burials::Profile>);
    field!(61, crate::disturbance::Cairns);
    field!(62, crate::spells::Magic);
    field!(63, crate::ritual::Rituals);
    field!(65, Vec<Option<u64>>);
    field!(66, crate::expedition::Expeditions);
    field!(67, crate::leads::Quests);
    field!(68, crate::elven::ElvenCups);
    field!(69, crate::blade::Blade);
    field!(70, crate::below::Below);
    field!(71, crate::gate::GateState);
    field!(72, crate::deep_talk::DeepTalk);
    field!(73, crate::country::Abroad);
    field!(74, crate::wild::Wild);
    field!(75, crate::wild::Setting);
    field!(76, crate::wildlife::Wildlife);
    field!(77, crate::wayside::Wayside);
    field!(78, crate::village::Village);
    field!(79, crate::melee::Melee);
    field!(80, crate::landmarks::Landmarks);
    field!(81, crate::jobs::Jobs);
    field!(82, crate::trainer::Training);
    field!(83, crate::remains::Remains);
    field!(84, crate::delves::Delves);
    field!(85, crate::odrun::Odrun);
    field!(86, crate::bushcraft::Bush);
    field!(87, crate::dog::Kennel);
    field!(87, crate::homes::Yard);
    field!(88, crate::beasts::Stable);
    field!(89, crate::engines::Engines);
    field!(90, crate::palisade::Palisade);
    field!(91, crate::wanderers::Wanderers);
    field!(92, crate::look::Looks);
    field!(93, crate::potions::Potions);
    field!(95, crate::crews::Crews);
    let end = raw.len() - remaining.len();
    raw.splice(end..end, missing);
    Ok(())
}

pub fn load_replay(dir: &Path) -> Result<Replay, SaveError> {
    decode_replay(&fs::read(dir.join(REPLAY_FILE))?)
}

fn decode_replay(bytes: &[u8]) -> Result<Replay, SaveError> {
    let version = split(bytes)?.0.version;
    let mut replay = read_replay(bytes, version)?;
    if version < 90 && replay.start.camp_is_old() {
        return Err(SaveError::Corrupt(
            "this replay walks the old camp layout".into(),
        ));
    }
    restore_invitation(&mut replay.start, version, None);
    replay.start.refresh_mood();
    if version < 66 {
        replay.start.restore_treatment(version);
    }
    if version < 78 {
        build_the_village(&mut replay.start);
    }
    if version < 82 {
        replay.start.redeem_points();
    }
    if version < LAYERS {
        replay.start.sort_layers();
        replay.start.looks.own = crate::look::Look::of(replay.start.background());
    }
    replay.start.clear_first_cairn_signs();
    Ok(replay)
}

// A game saved on the hexagon where the village now is has only the bare
// farmland in it.
fn build_the_village(world: &mut World) {
    if world.in_the_wild() == Some(crate::country::map().village()) {
        crate::village::raise(world);
    }
}

// Keep the original answer available when matching a replay to a save.
fn read_replay(bytes: &[u8], version: u32) -> Result<Replay, SaveError> {
    let mut replay = match version {
        43 => {
            return Err(SaveError::Corrupt(
                "this replay walks the old camp layout".into(),
            ))
        }
        44 => {
            return Err(SaveError::Corrupt(
                "this replay was made before the perks were counted".into(),
            ))
        }
        45 => {
            return Err(SaveError::Corrupt(
                "this replay was made before the later rites".into(),
            ))
        }
        46 => {
            return Err(SaveError::Corrupt(
                "this replay was made before the forgiving mode".into(),
            ))
        }
        47 => {
            return Err(SaveError::Corrupt(
                "this replay was made before the first expedition's hints".into(),
            ))
        }
        48.. if version < VERSION => {
            let (_, mut raw) = unpack(bytes)?;
            restore_world_tail(&mut raw, version, true)?;
            let corrupt = |_| SaveError::Corrupt("the replay cannot be read".into());
            let mut replay: Replay = postcard::from_bytes(&raw).map_err(corrupt)?;
            if version < 53 {
                replay.start.restore_voice();
            }
            replay
        }
        _ => decode::<Replay>(bytes)?.1,
    };
    if version < 95 {
        replay.start.restore_crews();
    }
    replay.start.odrun_breath();
    Ok(replay)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::geom::Dir8;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("dungeon-blade-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn played(seed: u64, steps: usize) -> (World, Vec<Action>) {
        let mut world = World::new_practice(
            seed,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        let moves = [
            Action::Move(Dir8::E),
            Action::Move(Dir8::S),
            Action::Search,
            Action::Sneak(Dir8::E),
            Action::Wait,
            Action::Move(Dir8::SE),
            Action::Listen,
        ];
        let mut taken = Vec::new();
        for i in 0..steps {
            let action = moves[i % moves.len()];
            world.perform(action);
            taken.push(action);
        }
        (world, taken)
    }

    /// A file as a version before 47 wrote it: its header had no word
    /// of forgiving.
    fn pack_old(header: &Header, raw: &[u8]) -> Vec<u8> {
        let mut bytes = pack(header, raw).unwrap();
        let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        // The flag is the header's last byte.
        bytes.remove(12 + len - 1);
        bytes[8..12].copy_from_slice(&(len as u32 - 1).to_le_bytes());
        bytes
    }

    // Rebuild historical postcard bytes from the fields actually present
    // in the fixture, independent of the loader's default values.
    fn old_visit(w: &World, version: u32, actions: Option<&[Action]>) -> Vec<u8> {
        let mut header = Header::of(w);
        header.version = version;
        let mut tail = Vec::new();
        if version < 44 {
            tail.extend(postcard::to_allocvec(&w.settlement).unwrap());
        }
        if version < 45 {
            tail.extend(postcard::to_allocvec(&w.perks).unwrap());
        }
        if version < 46 {
            tail.extend(postcard::to_allocvec(&w.later).unwrap());
        }
        if version < 47 {
            tail.extend(postcard::to_allocvec(&w.forgiving).unwrap());
        }
        if version < 48 {
            tail.extend(postcard::to_allocvec(&w.hints).unwrap());
        }
        if version < 52 {
            tail.extend(postcard::to_allocvec(&w.dealings).unwrap());
        }
        if version < 53 {
            tail.extend(postcard::to_allocvec(&w.voices).unwrap());
        }
        if version < 54 {
            tail.extend(postcard::to_allocvec(&w.loot_shares).unwrap());
        }
        if version < 55 {
            tail.extend(postcard::to_allocvec(&w.silver).unwrap());
        }
        if version < 56 {
            tail.extend(postcard::to_allocvec(&w.guests).unwrap());
        }
        if version < 57 {
            tail.extend(postcard::to_allocvec(&w.goods).unwrap());
        }
        if version < 58 {
            tail.extend(postcard::to_allocvec(&w.meetings).unwrap());
        }
        if version < 59 {
            tail.extend(postcard::to_allocvec(&(&w.raids, &w.dug, &w.crown)).unwrap());
        }
        if version < 60 {
            tail.extend(postcard::to_allocvec(&w.burial_profiles).unwrap());
        }
        if version < 61 {
            tail.extend(postcard::to_allocvec(&w.cairns).unwrap());
        }
        if version < 62 {
            tail.extend(postcard::to_allocvec(&w.magic).unwrap());
        }
        if version < 63 {
            tail.extend(postcard::to_allocvec(&w.rituals).unwrap());
        }
        if version < 65 {
            tail.extend(postcard::to_allocvec(&w.recovery).unwrap());
        }
        if version < 66 {
            tail.extend(postcard::to_allocvec(&w.expeditions).unwrap());
        }
        if version < 67 {
            tail.extend(postcard::to_allocvec(&w.quests).unwrap());
        }
        if version < 68 {
            tail.extend(postcard::to_allocvec(&w.elven).unwrap());
        }
        if version < 69 {
            tail.extend(postcard::to_allocvec(&w.blade).unwrap());
        }
        if version < 70 {
            tail.extend(postcard::to_allocvec(&w.below).unwrap());
        }
        if version < 71 {
            tail.extend(postcard::to_allocvec(&w.gate).unwrap());
        }
        if version < 72 {
            tail.extend(postcard::to_allocvec(&w.deep_talk).unwrap());
        }
        if version < 73 {
            tail.extend(postcard::to_allocvec(&w.country).unwrap());
        }
        if version < 74 {
            tail.extend(postcard::to_allocvec(&w.wild).unwrap());
        }
        if version < 75 {
            tail.extend(postcard::to_allocvec(&w.setting).unwrap());
        }
        if version < 76 {
            tail.extend(postcard::to_allocvec(&w.wildlife).unwrap());
        }
        if version < 77 {
            tail.extend(postcard::to_allocvec(&w.wayside).unwrap());
        }
        if version < 78 {
            tail.extend(postcard::to_allocvec(&w.village).unwrap());
        }
        if version < 79 {
            tail.extend(postcard::to_allocvec(&w.melee).unwrap());
        }
        if version < 80 {
            tail.extend(postcard::to_allocvec(&w.landmarks).unwrap());
        }
        if version < 81 {
            tail.extend(postcard::to_allocvec(&w.jobs).unwrap());
        }
        if version < 82 {
            tail.extend(postcard::to_allocvec(&w.training).unwrap());
        }
        if version < 83 {
            tail.extend(postcard::to_allocvec(&w.remains).unwrap());
        }
        if version < 84 {
            tail.extend(postcard::to_allocvec(&w.delves).unwrap());
        }
        if version < 85 {
            tail.extend(postcard::to_allocvec(&w.odrun).unwrap());
        }
        if version < 86 {
            tail.extend(postcard::to_allocvec(&w.bush).unwrap());
        }
        if version < 87 {
            tail.extend(postcard::to_allocvec(&w.kennel).unwrap());
            tail.extend(postcard::to_allocvec(&w.yard).unwrap());
        }
        if version < 88 {
            tail.extend(postcard::to_allocvec(&w.stable).unwrap());
        }
        if version < 89 {
            tail.extend(postcard::to_allocvec(&w.engines).unwrap());
        }
        if version < 90 {
            tail.extend(postcard::to_allocvec(&w.pales).unwrap());
        }
        if version < 91 {
            tail.extend(postcard::to_allocvec(&w.wanderers).unwrap());
        }
        if version < 92 {
            tail.extend(postcard::to_allocvec(&w.looks).unwrap());
        }
        if version < 93 {
            tail.extend(postcard::to_allocvec(&w.potions).unwrap());
        }
        if version < 95 {
            tail.extend(postcard::to_allocvec(&w.crews).unwrap());
        }
        let raw = postcard::to_allocvec(w).unwrap();
        let mut body = raw.strip_suffix(tail.as_slice()).unwrap().to_vec();
        if let Some(actions) = actions {
            body.extend(postcard::to_allocvec(actions).unwrap());
        }
        if version < 47 {
            pack_old(&header, &body)
        } else {
            pack(&header, &body).unwrap()
        }
    }

    /// Historical fixtures can contain moves, but no witness trail was
    /// recorded before v62. Preserve the rest of the world for full equality.
    fn historical_visit(steps: usize) -> (World, Vec<Action>) {
        let (mut w, actions) = played(7, steps);
        w.magic.liquids = Default::default();
        w.pales = Default::default();
        w.wanderers = Default::default();
        (w, actions)
    }

    fn injured_looter() -> World {
        use crate::wound::{Location, Severity, Wound};
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        old.skip((light::DAY_TURNS + light::NIGHT_TURNS) / 2, &mut Vec::new());
        old.player_mut().health.wounds = vec![
            Wound {
                location: Location::Legs,
                severity: Severity::Serious,
                treated: true,
            },
            Wound {
                location: Location::Head,
                severity: Severity::Light,
                treated: false,
            },
            Wound {
                location: Location::Body,
                severity: Severity::Light,
                treated: true,
            },
        ];
        old
    }

    fn migrated_patient(old: &World, version: u32) -> World {
        let w = decode_world(&old_visit(old, version, None)).unwrap();
        assert_eq!(w.expeditions, crate::expedition::Expeditions::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(old, version, Some(&actions))).unwrap();
        assert_eq!(replay.start, w);
        assert_eq!(replay.actions, actions);
        w
    }

    fn check_recovery_round_trip(w: &World, expected: &[Option<u64>]) {
        let header = Header::of(w);
        let loaded = decode_world(&encode(&header, w).unwrap()).unwrap();
        assert_eq!(loaded.recovery, expected);
        assert_eq!(loaded.expeditions, w.expeditions);
        let mut replay = Replay::new(w);
        replay.actions.extend([Action::Wait, Action::Search]);
        let restored = decode_replay(&encode(&header, &replay).unwrap()).unwrap();
        assert_eq!(restored.start, loaded);
        assert_eq!(restored.run(), replay.run());
    }

    #[test]
    fn version_66_starts_with_no_leads_in_worlds_and_replays() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let actions = [Action::Wait, Action::Search];
        let w = decode_world(&old_visit(&old, 66, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.quests, crate::leads::Quests::default());
        assert!(w.leads().is_empty());
        let replay = decode_replay(&old_visit(&old, 66, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_67_starts_with_no_cup_seen_in_worlds_and_replays() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 67, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.elven, crate::elven::ElvenCups::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 67, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_68_starts_with_no_piece_of_the_blade_found() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 68, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.blade, crate::blade::Blade::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 68, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_71_starts_with_a_wyrm_nobody_has_spoken_with() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 71, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.deep_talk, crate::deep_talk::DeepTalk::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 71, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_73_starts_with_open_ground_nobody_has_walked() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 73, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.wild, crate::wild::Wild::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 73, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_76_starts_with_nothing_sown_and_no_tomb_known() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 76, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.wayside, crate::wayside::Wayside::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 76, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_74_keeps_its_fields_as_they_were_with_nothing_round_them() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 74, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.setting, crate::wild::Setting::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 74, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_75_has_no_herds_until_somebody_walks_there() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 75, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.wildlife, crate::wildlife::Wildlife::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 75, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_78_starts_with_nothing_maimed_and_no_move_known() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 78, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.melee, crate::melee::Melee::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 78, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_83_starts_with_no_kept_house_on_the_map() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 83, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.delves, crate::delves::Delves::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 83, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_79_starts_with_neither_landmark_on_the_map() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 79, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.landmarks, crate::landmarks::Landmarks::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 79, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_82_has_its_dead_but_none_of_the_first_cairns() {
        let (mut old, _) = played(7, 0);
        old.remains = Default::default();
        let w = decode_world(&old_visit(&old, 82, None)).unwrap();
        assert_eq!(w, old);
        assert!(w
            .structures()
            .any(|(id, s)| s.kind.is_burial() && w.dead_in(id).is_some()));
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 82, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_84_has_a_camp_where_nobody_spoke_of_the_master() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 84, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.master(), crate::odrun::Master::Unasked);
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 84, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_85_has_picked_nothing_and_is_warm() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 85, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.bush, crate::bushcraft::Bush::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 85, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_94_preserves_the_field_and_replay_before_the_crew_roll() {
        let (old, actions) = historical_visit(3);
        let loaded = decode_world(&old_visit(&old, 94, None)).unwrap();
        let replay = decode_replay(&old_visit(&old, 94, Some(&actions))).unwrap();
        assert_eq!(loaded, old);
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_94_recognises_a_party_already_in_the_field() {
        let mut old = World::from_rows(
            &[
                "##################",
                "#@...............#",
                "#................#",
                "##################",
            ],
            Background::Thief,
            42,
        );
        let r = old.new_rival().unwrap();
        let g = old.spawn_gang(crate::GridPos::new(1, 10, 1), 3).unwrap();
        let loaded = decode_world(&old_visit(&old, 94, None)).unwrap();
        let replay = decode_replay(&old_visit(&old, 94, Some(&[]))).unwrap();
        assert_eq!(loaded.crews, replay.start.crews);
        assert_eq!(loaded.crew_slot(g), Some(r));
        assert_eq!(loaded.rivals[r].leader, old.rivals[r].leader);
        assert_eq!(loaded.play_rng, old.play_rng);
        assert_eq!(loaded.rng, old.rng);
        for id in loaded.gang_alive(g) {
            assert_eq!(
                loaded.crew_member_name(g, id),
                Some(loaded.actor(id).name.as_str())
            );
        }
    }

    #[test]
    fn version_93_keeps_the_guided_trip_and_the_breath_given_to_odrun() {
        use crate::dialogue::Topic;
        use crate::tutorial::{Choice, Lesson};

        let (mut old, _) = played(7, 0);
        old.region = Some(crate::region::Region::new(7));
        old.start_at_camp(30);
        old.perform(Action::AnswerGuide(Choice::Accept));
        let full = old.player().stamina_max();
        old.qa_odrun("home").unwrap();
        assert!(old.player().stamina_max() < full);

        let mut w = decode_world(&old_visit(&old, 93, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Lesson::Basics)));
        let actions = [Action::Wait];
        let replay = decode_replay(&old_visit(&old, 93, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);

        let mut next = Replay::new(&w);
        next.actions.push(Action::AnswerGuide(Choice::StudyMap));
        w.perform(next.actions[0]);
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Lesson::Country)));
        let bytes = encode(&Header::of(&w), &w).unwrap();
        assert_eq!(decode_world(&bytes).unwrap(), w);
        let bytes = encode(&Header::of(&next.start), &next).unwrap();
        assert_eq!(decode_replay(&bytes).unwrap().run(), w);
    }

    #[test]
    fn version_92_knows_no_potions() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 92, None)).unwrap();
        assert_eq!(w, old);
        assert!(w.potions.known.is_empty() && w.potions_running().is_empty());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 92, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_91_has_the_look_of_its_background() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 91, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.look(), crate::look::Look::of(old.background()));
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 91, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_89_has_no_stakes_set() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 89, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.palisade().0, 0);
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 89, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_88_has_no_engines() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 88, None)).unwrap();
        assert_eq!(w, old);
        assert!(w.rolling_stones().is_empty() && w.sunk_here().is_none());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 88, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_87_has_no_horses() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 87, None)).unwrap();
        assert_eq!(w, old);
        assert!(w.beasts().is_empty());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 87, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_86_has_no_dog() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 86, None)).unwrap();
        assert_eq!(w, old);
        assert!(!w.has_dog());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 86, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_80_starts_with_a_village_that_has_heard_nothing() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 80, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.jobs, crate::jobs::Jobs::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 80, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_81_gives_silver_for_the_points_that_were_left() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        (old.camp.old_points, old.camp.old_fun) = (2, 40);
        let bytes = old_visit(&old, 81, None);
        let replay = decode_replay(&old_visit(&old, 81, Some(&[Action::Wait]))).unwrap();
        old.redeem_points();
        assert_eq!(old.camp.banked, 2400);
        assert_eq!(decode_world(&bytes).unwrap(), old);
        assert_eq!(replay.start, old);
    }

    #[test]
    fn version_72_starts_with_a_country_nobody_has_walked() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 72, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.country, crate::country::Abroad::default());
        assert!(w.at_camp() && w.abroad().is_none());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 72, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_70_starts_with_no_questions_about_the_gate() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 70, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.gate, crate::gate::GateState::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 70, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_69_starts_with_nobody_met_below() {
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let w = decode_world(&old_visit(&old, 69, None)).unwrap();
        assert_eq!(w, old);
        assert_eq!(w.below, crate::below::Below::default());
        let actions = [Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&old, 69, Some(&actions))).unwrap();
        assert_eq!((replay.start, &replay.actions[..]), (old, &actions[..]));
    }

    #[test]
    fn version_65_shortens_only_the_remaining_time_of_a_treated_light_wound_once() {
        let mut old = injured_looter();
        let day = (light::DAY_TURNS + light::NIGHT_TURNS) * crate::schedule::TURN;
        let now = old.time();
        let untreated = Some(now + 3 * day / 4);
        old.recovery = vec![None, untreated, Some(now + day / 2)];
        let expected = [Some(now + 3 * day), untreated, Some(now + day / 4)];
        let mut w = migrated_patient(&old, 65);
        assert_eq!(w.recovery, expected);
        w.expeditions.digs = 2;
        w.skip(60, &mut Vec::new());
        check_recovery_round_trip(&w, &expected);
    }

    #[test]
    fn version_64_starts_recovery_at_load_and_later_saves_keep_the_deadline() {
        use crate::wound::{Location, Severity};
        let old = injured_looter();
        let day = (light::DAY_TURNS + light::NIGHT_TURNS) * crate::schedule::TURN;
        let serious = Some(old.time() + 3 * day);
        let untreated = Some(old.time() + day);
        let treated = Some(old.time() + day / 2);
        for version in [48, 64] {
            let mut w = migrated_patient(&old, version);
            assert_eq!(w.recovery, [serious, untreated, treated]);

            // A later injury gets its own deadline. None of the clocks
            // should restart when we load a current world or replay.
            w.skip(300, &mut Vec::new());
            w.add_wound(Location::Body, Severity::Light, &mut Vec::new());
            let later = Some(w.time() + day);
            w.skip(60, &mut Vec::new());
            check_recovery_round_trip(&w, &[serious, untreated, treated, later]);
        }
    }

    #[test]
    fn version_63_keeps_water_and_the_keepers_counter_in_worlds_and_replays() {
        use crate::camp::{Deal, Revel};
        let (old, _) = played(7, 0);
        let actions = [
            Action::Deal(Deal::Meal),
            Action::Deal(Deal::Revel(Revel::DrinkAndDice, 10)),
        ];
        let w = decode_world(&old_visit(&old, 63, None)).unwrap();
        assert_eq!(w, old);
        assert!(w.carried_items().iter().any(|&id| {
            w.item(id).kind == crate::ItemKind::Waterskin
                && w.item(id).fuel == crate::provisions::rules().skin_drinks
        }));
        let replay = decode_replay(&old_visit(&old, 63, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_62_keeps_magic_scrolls_and_actions_before_preparation() {
        let (mut old, _) = played(7, 0);
        old.teach(crate::rite::RiteId::CorpseLight);
        old.teach(crate::rite::RiteId::RedSight);
        let actions = [
            Action::Rite(
                crate::rite::RiteId::CorpseLight,
                crate::rite::RiteChoice::None,
            ),
            Action::Wait,
        ];
        let w = decode_world(&old_visit(&old, 62, None)).unwrap();
        assert_eq!(w, old);
        assert!(w.knows_ritual(crate::ritual::Ritual::EternalFlame));
        assert!(w.knows_ritual(crate::ritual::Ritual::BloodScrying));
        assert!(w.knows_spell(crate::spells::Spell::RedSight));
        let replay = decode_replay(&old_visit(&old, 62, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_61_keeps_rites_and_replay_actions_before_the_three_schools() {
        let (mut old, _) = played(7, 0);
        old.sorcery.known.push(crate::rite::RiteId::BlackFire);
        old.magic = Default::default();
        let actions = [Action::Wait, Action::Search];
        let world = decode_world(&old_visit(&old, 61, None)).unwrap();
        assert_eq!(world, old);
        assert!(world.knows_spell(crate::spells::Spell::BlackFire));
        let replay = decode_replay(&old_visit(&old, 61, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_60_keeps_profiles_and_actions_with_undisturbed_cairns() {
        use crate::burials::{Hazards, Kind, Profile, Wealth};
        let (mut old, _) = played(7, 0);
        old.burial_profiles.push(Profile {
            kind: Kind::Priest,
            wealth: Wealth::Rich,
            hazards: Hazards::Guarded,
            decoy: None,
        });
        let actions = [Action::Move(Dir8::E), Action::Search, Action::Wait];
        let world = decode_world(&old_visit(&old, 60, None)).unwrap();
        assert_eq!(world.cairns, crate::disturbance::Cairns::default());
        assert_eq!(world, old);
        let replay = decode_replay(&old_visit(&old, 60, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_59_keeps_its_graves_and_replay_actions_without_rolling_profiles() {
        let (mut old, _) = played(7, 0);
        let at = old.player().pos;
        old.raids.deferred.insert(2);
        old.dug.push(at);
        old.crown = Some((at.offset(3, 5), 10));
        let actions = [Action::Dig(at.offset(1, 0)), Action::Search];
        let world = decode_world(&old_visit(&old, 59, None)).unwrap();
        assert!(world.burial_profiles.is_empty());
        assert_eq!(world, old);
        let replay = decode_replay(&old_visit(&old, 59, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_58_keeps_personal_history_and_replay_actions_on_an_unchanged_field() {
        let (mut old, _) = played(7, 0);
        old.region = Some(crate::region::Region::new(7));
        old.meetings.met.insert("smith".into());
        old.enjoy_meal();
        old.goods.found(crate::ItemId(3), 2, &[1]);
        old.guests.tutorial = Tutorial::Off;
        let world = decode_world(&old_visit(&old, 58, None)).unwrap();
        assert_eq!(world, old);
        assert_eq!(world.player().character.mood_check(), 1);
        assert!(world.dug.is_empty() && world.crown.is_none());
        assert_eq!(world.raids, crate::raids::Reports::default());
        let actions = [
            Action::Wait,
            Action::Meet(crate::meetings::Contact::Fighter),
        ];
        let replay = decode_replay(&old_visit(&old, 58, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.start.player().character.mood_check(), 1);
        assert_eq!(replay.actions, actions);
        let saved = encode(&Header::of(&world), &world).unwrap();
        assert_eq!(decode_world(&saved).unwrap(), old);
    }

    #[test]
    fn older_region_games_wait_for_camp_and_offer_only_once() {
        let (mut old, _) = played(7, 0);
        old.region = Some(crate::region::Region::new(7));
        for version in 55..=57 {
            let mut w = decode_world(&old_visit(&old, version, None)).unwrap();
            assert!(!w.at_camp() && !w.guide_waiting());
            assert_eq!(w.guests.tutorial, Tutorial::Offer);
            let replay = decode_replay(&old_visit(&old, version, Some(&[Action::Wait]))).unwrap();
            assert_eq!(replay.start, w);
            assert_eq!(replay.actions, [Action::Wait]);

            w.player_mut().pos = w.camp_bed.unwrap();
            w.refresh_sight();
            assert!(w.guide_waiting());
            w.perform(Action::AnswerGuide(crate::tutorial::Choice::Refuse));
            w.meetings.met.insert("smith".into());
            w.meetings.mood = 2;
            let loaded = decode_world(&encode(&Header::of(&w), &w).unwrap()).unwrap();
            assert_eq!(loaded.guests.tutorial, Tutorial::Off);
            assert!(loaded.meetings.met.contains("smith"));
            assert_eq!(loaded.mood(), 2);
        }
    }

    #[test]
    fn version_57_keeps_guest_progress_and_goods_before_replay_actions() {
        use crate::tutorial::Lesson;
        let (mut old, _) = played(7, 0);
        old.region = Some(crate::region::Region::new(7));
        old.start_at_camp(30);
        old.goods.found(crate::ItemId(3), 2, &[1]);
        old.goods.settled.insert(1);
        let actions = [Action::KeepFinds(1, 120, crate::silver::Answer::Pay)];
        for tutorial in [
            Tutorial::Offer,
            Tutorial::Paid {
                pages: vec![Lesson::Basics],
                behind: None,
            },
            Tutorial::Paid {
                pages: vec![Lesson::Basics, Lesson::Home],
                behind: None,
            },
        ] {
            old.guests.tutorial = tutorial;
            let w = decode_world(&old_visit(&old, 57, None)).unwrap();
            assert_eq!(w, old);
            let replay = decode_replay(&old_visit(&old, 57, Some(&actions))).unwrap();
            assert_eq!(replay.start, old);
            assert_eq!(replay.actions, actions);
        }
    }

    #[test]
    fn a_matching_legacy_replay_can_establish_a_refusal() {
        let dir = scratch("invitation");
        fs::create_dir_all(&dir).unwrap();
        let (mut w, _) = played(7, 0);
        w.region = Some(crate::region::Region::new(7));
        w.start_at_camp(30);
        let mut start = w.clone();
        let refusal = Action::AnswerGuide(crate::tutorial::Choice::Refuse);
        w.perform(refusal);
        fs::write(dir.join(WORLD_FILE), old_visit(&w, 57, None)).unwrap();
        let path = dir.join(REPLAY_FILE);
        fs::write(&path, old_visit(&start, 57, Some(&[refusal]))).unwrap();
        assert_eq!(load(&dir).unwrap().guests.tutorial, Tutorial::Off);
        assert_eq!(
            load_replay(&dir).unwrap().run().guests.tutorial,
            Tutorial::Off
        );

        fs::write(&path, old_visit(&start, 57, Some(&[Action::Wait]))).unwrap();
        assert!(load(&dir).unwrap().guide_waiting());
        start.region = Some(crate::region::Region::new(8));
        fs::write(&path, old_visit(&start, 57, Some(&[refusal]))).unwrap();
        assert!(load(&dir).unwrap().guide_waiting());
        fs::write(&path, b"incomplete replay").unwrap();
        assert!(load(&dir).unwrap().guide_waiting());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn version_56_keeps_existing_silver_and_adds_no_claims_on_old_items() {
        let (mut old, actions) = historical_visit(3);
        old.loot_shares.insert(1, 15);
        old.silver.counted.insert(4, 17);
        assert_eq!(decode_world(&old_visit(&old, 56, None)).unwrap(), old);
        let replay = decode_replay(&old_visit(&old, 56, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn before_guests_worlds_and_replays_keep_shares_and_actions() {
        let (mut old, _) = played(7, 0);
        old.loot_shares.insert(3, 20);
        old.silver.counted.insert(4, 17);
        assert_eq!(decode_world(&old_visit(&old, 55, None)).unwrap(), old);
        let actions = vec![
            Action::Wait,
            Action::DivideSilver(3, crate::silver::Answer::Pay),
        ];
        let replay = decode_replay(&old_visit(&old, 55, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn version_54_preserves_share_contracts_and_replay_actions() {
        let (mut old, actions) = historical_visit(3);
        old.loot_shares.insert(1, 15);
        assert_eq!(decode_world(&old_visit(&old, 54, None)).unwrap(), old);
        let replay = decode_replay(&old_visit(&old, 54, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn before_shares_worlds_and_replays_keep_accounts_voices_and_actions() {
        let (mut old, _) = played(7, 0);
        old.dealings.street.insert(2, Default::default());
        old.practice_voice(crate::voices::Era::Hesk);
        assert_eq!(decode_world(&old_visit(&old, 53, None)).unwrap(), old);
        let actions = vec![
            Action::Wait,
            Action::BargainWith(
                crate::burglars::Partner::Walker(1, 2),
                crate::burglars::Offer::Join(50),
            ),
        ];
        let replay = decode_replay(&old_visit(&old, 53, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn ghosts_in_older_saves_and_replays_keep_their_names() {
        let (mut w, _) = played(7, 0);
        w.practice_voice(crate::voices::Era::Hesk);
        let loaded = decode_world(&old_visit(&w, 52, None)).unwrap();
        assert_eq!(loaded.whisperer(), w.whisperer());
        assert!(loaded.ghost_topic().is_some());
        let actions = vec![Action::Wait, Action::Search];
        let replay = decode_replay(&old_visit(&w, 52, Some(&actions))).unwrap();
        assert_eq!(replay.start, loaded);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn before_dealings_worlds_and_replays_keep_their_actions() {
        let (old, _) = historical_visit(20);
        assert_eq!(decode_world(&old_visit(&old, 51, None)).unwrap(), old);
        let actions = vec![Action::Wait, Action::Wait];
        let replay = decode_replay(&old_visit(&old, 51, Some(&actions))).unwrap();
        assert_eq!(replay.start, old);
        assert_eq!(replay.actions, actions);
    }

    #[test]
    fn a_world_from_before_the_forgiving_mode_loads_unforgiving() {
        let (old, _) = historical_visit(20);
        assert!(!old.forgiving());
        let bytes = old_visit(&old, 46, None);
        let (read, _) = split(&bytes).unwrap();
        assert_eq!((read.version, read.forgiving), (46, false));
        assert_eq!(read.looter, old.player().name);
        assert_eq!(decode_world(&bytes).unwrap(), old);
    }

    #[test]
    fn a_world_from_before_the_hints_loads_with_nothing_said() {
        let (mut old, _) = historical_visit(20);
        old.hints = crate::hints::Hints::default();
        let bytes = old_visit(&old, 47, None);
        assert_eq!(decode_world(&bytes).unwrap(), old);
    }

    #[test]
    fn a_forgiving_world_says_so_on_the_menu() {
        let (mut w, _) = played(7, 3);
        w.set_forgiving(true);
        let dir = scratch("forgiving");
        save(&dir, &w).unwrap();
        let header = peek(&dir).unwrap();
        assert!(header.forgiving);
        assert!(header.line().ends_with("(a forgiving world)"));
        assert!(load(&dir).unwrap().forgiving());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_world_from_before_the_later_rites_loads_with_none_running() {
        let (mut old, _) = historical_visit(20);
        old.later = crate::later::Later::default();
        let bytes = old_visit(&old, 45, None);
        assert_eq!(decode_world(&bytes).unwrap(), old);
    }

    #[test]
    fn a_world_from_before_the_perks_loads_with_nothing_counted() {
        let (mut old, _) = historical_visit(20);
        old.perks = crate::perk::PerkState::default();
        old.later = crate::later::Later::default();
        let bytes = old_visit(&old, 44, None);
        assert_eq!(decode_world(&bytes).unwrap(), old);
    }

    #[test]
    fn the_previous_camp_keeps_its_chest_and_loose_gear() {
        use crate::{GridPos, ItemKind, ItemLocation, StructureKind};
        let (mut old, _) = played(7, 0);
        old.start_at_camp(30);
        let level = old.player().pos.level;
        let bed = GridPos::new(level, 13, 15);
        old.player_mut().pos = bed;
        old.camp_bed = Some(bed);
        let stash = old
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && s.pos.level == level)
            .unwrap()
            .1
            .container
            .unwrap();
        old.spawn_item(ItemKind::Brooch, ItemLocation::Container(stash))
            .unwrap();
        old.spawn_item(ItemKind::Torc, ItemLocation::Ground(bed))
            .unwrap();

        // Version 43 ended at camp_bed. Recreate that payload without
        // storing a compressed save in the source tree.
        let bytes = old_visit(&old, 43, None);
        let w = decode_world(&bytes).unwrap();
        let p = w.player().pos;
        assert_eq!((p.x, p.y, w.purse()), (89, 82, 300));
        assert_eq!(w.camp_folk().count(), 11);
        assert!(w.route_to(111, 96).is_some());
        let chest = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && s.pos.level == p.level)
            .unwrap()
            .1;
        assert_eq!(chest.pos, p.offset(1, 0));
        assert!(w
            .container(chest.container.unwrap())
            .items()
            .iter()
            .any(|(i, _, _)| w.item(*i).kind == ItemKind::Brooch));
        assert!(w
            .current_level()
            .cell(p.x, p.y)
            .unwrap()
            .items
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::Torc));
        let next = encode(&Header::of(&w), &w).unwrap();
        assert_eq!(decode_world(&next).unwrap(), w);
    }

    #[test]
    fn every_field_has_a_file_of_its_own_and_a_new_start_clears_them() {
        use crate::region::{move_field, Shelf};
        let dir = scratch("fields");
        let mut world = World::new_region_game(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
            &mut |_| {},
        );
        world.learn_field(1);
        if !world.at_camp() {
            world.travel(&mut Vec::new());
        }
        let first = world.mounds().len();
        let burials = world.burial_profiles.clone();
        assert_eq!(burials.len(), first);
        let unrest = world.cairns.zones.entry(1).or_default();
        unrest.level = 37;
        unrest.turns = 9;
        let cairns = world.cairns.clone();
        let mut shelf = FieldShelf::new(&dir);
        move_field(&mut world, 1, &mut shelf, &mut |_| {}).unwrap();
        assert_ne!(world.burial_profiles, burials);
        assert_eq!(world.cairns, crate::disturbance::Cairns::default());
        save(&dir, &world).unwrap();
        assert_eq!(shelf.sizes().len(), 1, "the field that was left");
        assert_eq!(shelf.sizes()[0].0, 0);
        // The field left is whole on disk, and the one stood in loads.
        let kept = shelf.take(0).unwrap().expect("the first field");
        assert_eq!(kept.mounds().len(), first);
        assert_eq!(kept.burial_profiles, burials);
        assert_eq!(kept.cairns, cairns);
        let loaded = load(&dir).unwrap();
        assert_eq!(loaded, world);
        assert_eq!(loaded.region().unwrap().here, 1);
        assert!(shelf.take(5).unwrap().is_none(), "never walked to");
        // A new looter's start leaves none of it behind.
        forget(&dir).unwrap();
        assert!(shelf.sizes().is_empty());
        assert_eq!(peek(&dir), Err(SaveError::Missing));
    }

    #[test]
    fn old_first_field_signs_are_unlinked_in_both_a_save_and_its_replay() {
        use crate::StructureKind;
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        w.lay_old_signs();
        // Fields made before the surrounding moor was added have no hex.
        w.setting = Default::default();
        w.hints.shown = 0b1010_0101;
        let trail = w.camp.trailhead.unwrap();
        let signs: Vec<_> = w
            .structures()
            .filter_map(|(id, s)| {
                (!s.gone
                    && s.pos.level == trail.level
                    && matches!(
                        s.kind,
                        StructureKind::Signpost | StructureKind::DiggersTip(_)
                    ))
                .then_some((id, s.pos))
            })
            .collect();
        assert_eq!(signs.len(), crate::hints::TIPS + 1);
        let chest = w.spawn_structure(StructureKind::Chest, trail.offset(1, 0));
        let header = Header::of(&w);
        let game = decode_world(&encode(&header, &w).unwrap()).unwrap();
        let replay = decode_replay(&encode(&header, &Replay::new(&w)).unwrap()).unwrap();
        for loaded in [&game, &replay.start] {
            assert_eq!(loaded.hints, w.hints);
            assert_eq!(loaded.camp.trailhead, Some(trail));
            assert_eq!(loaded.structure(chest), w.structure(chest));
            assert!(!loaded.by_signpost());
            for &(id, at) in &signs {
                assert!(loaded.structure(id).gone);
                assert!(!loaded.levels[at.level]
                    .cell(at.x, at.y)
                    .unwrap()
                    .structures
                    .contains(&id));
            }
        }
        let mut practice = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        practice.region = Some(crate::region::Region::new(7));
        let saved = encode(&Header::of(&practice), &practice).unwrap();
        assert!(decode_world(&saved).unwrap() == practice);
    }

    #[test]
    fn wall_checks_and_the_partial_cairn_clock_survive_world_and_replay_saves() {
        let mut w = World::from_rows(&["###", "#@+", "#.#", "###"], Background::Thief, 7);
        let door = w.structures().next().unwrap().0;
        let missed = w.spawn_structure(
            crate::StructureKind::Flagstone,
            w.player().pos.offset(0, -1),
        );
        w.structures[missed.0 as usize].hidden = true;
        w.cairns.glanced.extend([door, missed]);
        w.cairns.noticed.push(door);
        let unrest = w.cairns.zones.entry(1).or_default();
        unrest.level = 73;
        unrest.turns = 8;
        let header = Header::of(&w);
        let world = decode_world(&encode(&header, &w).unwrap()).unwrap();
        assert_eq!(world.cairns, w.cairns);
        let mut replay = Replay::new(&world);
        replay.actions.extend([Action::Move(Dir8::S), Action::Wait]);
        let loaded = decode_replay(&encode(&header, &replay).unwrap()).unwrap();
        assert_eq!(loaded.start.cairns, w.cairns);
        assert_eq!(loaded.actions, replay.actions);
        assert_eq!(loaded.run(), replay.run());
    }

    #[test]
    fn a_lower_cairn_keeps_its_stair_and_mound_across_a_save() {
        let b = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        let (x, y) = crate::validate::ways_down(&w)[0];
        let head = crate::GridPos::new(1, x, y);
        let foot = crate::GridPos::new(2, x, y);
        assert!(w.burial_label(head).is_some());
        assert_eq!(w.burial_label(foot), w.burial_label(head));
        assert_eq!(w.tomb_mark(foot), w.tomb_mark(head));
        assert_eq!(w.tier_at(foot), w.tier_at(head));
        w.player_mut().pos = head;
        w.refresh_sight();
        w.qa_stir(12);
        w.perform(Action::TakeStair);
        assert_eq!(w.player().pos, foot);
        assert!(!w.at_camp());
        assert!(w.cairn_disturbance().is_some_and(|n| n >= 12));
        let bytes = encode(&Header::of(&w), &w).unwrap();
        let mut loaded = decode_world(&bytes).unwrap();
        assert_eq!(loaded.player().pos, foot);
        assert!(loaded.is_lower_cairn_level(foot.level));
        assert_eq!(loaded.cairn_disturbance(), w.cairn_disturbance());
        loaded.perform(Action::TakeStair);
        assert_eq!(loaded.player().pos, head);
        assert!(loaded.cairn_disturbance().is_some_and(|n| n >= 12));
        loaded.levels[2].set_tile(x, y, crate::tile::Tile::EarthFloor);
        assert!(!crate::lower_cairns::validate(&loaded).is_empty());
    }

    #[test]
    fn a_saved_world_loads_back_the_same() {
        let dir = scratch("roundtrip");
        let (mut world, _) = played(7, 60);
        world.dug.push(crate::GridPos::new(0, 3, 5));
        world.crown = Some((crate::GridPos::new(0, 10, 8), 6));
        save(&dir, &world).unwrap();
        let loaded = load(&dir).unwrap();
        assert_eq!(loaded, world);

        // And goes on the same way from there.
        let (mut a, mut b) = (world, loaded);
        for _ in 0..40 {
            a.perform(Action::Move(Dir8::E));
            b.perform(Action::Move(Dir8::E));
        }
        assert_eq!(a, b);

        let header = peek(&dir).unwrap();
        assert_eq!(header.looter, "Ansa");
        assert_eq!(header.version, VERSION);
        assert_eq!(header.day, 1);
        assert_eq!(header.data_hash, crate::data::data().hash);
        assert_eq!(header.line(), "Ansa, Day 1 · Early morning");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_save_is_small_and_leaves_no_temporary_file() {
        let dir = scratch("size");
        let (world, _) = played(7, 10);
        save(&dir, &world).unwrap();
        save(&dir, &world).unwrap();
        let size = fs::metadata(dir.join(WORLD_FILE)).unwrap().len();
        assert!(size < 200_000, "{size} bytes");
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, [WORLD_FILE]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_saved_a_damaged_save_and_a_newer_save_each_say_so() {
        let dir = scratch("bad");
        assert_eq!(load(&dir).unwrap_err(), SaveError::Missing);
        assert_eq!(bones(&dir).unwrap(), []);

        let (world, _) = played(3, 5);
        save(&dir, &world).unwrap();
        let path = dir.join(WORLD_FILE);
        let good = fs::read(&path).unwrap();

        let mut cut = good.clone();
        cut.truncate(good.len() / 2);
        fs::write(&path, &cut).unwrap();
        assert!(matches!(load(&dir), Err(SaveError::Corrupt(_))));

        fs::write(&path, b"not a save at all").unwrap();
        assert!(matches!(load(&dir), Err(SaveError::Corrupt(_))));

        let mut newer = good.clone();
        newer[4..8].copy_from_slice(&(VERSION + 1).to_le_bytes());
        fs::write(&path, &newer).unwrap();
        let e = load(&dir).unwrap_err();
        assert_eq!(
            e,
            SaveError::Newer {
                found: VERSION + 1,
                known: VERSION
            }
        );
        assert!(e.to_string().contains("newer build"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_bodies_are_brought_forward_one_version_at_a_time() {
        fn one_to_two(body: &[u8]) -> Result<Vec<u8>, String> {
            let mut out = body.to_vec();
            out.push(2);
            Ok(out)
        }
        fn two_to_three(body: &[u8]) -> Result<Vec<u8>, String> {
            let mut out = body.to_vec();
            out.push(3);
            Ok(out)
        }
        fn broken(_: &[u8]) -> Result<Vec<u8>, String> {
            Err("the field list is gone".to_string())
        }
        let steps: &[Migration] = &[one_to_two, two_to_three];
        assert_eq!(upgrade(vec![1], 1, steps).unwrap(), [1, 2, 3]);
        assert_eq!(upgrade(vec![1], 2, steps).unwrap(), [1, 3]);
        assert_eq!(upgrade(vec![1], 3, steps).unwrap(), [1]);
        assert!(matches!(
            upgrade(vec![1], 1, &[broken]),
            Err(SaveError::Corrupt(_))
        ));
        // This build has a step for every version before its own.
        assert_eq!(MIGRATIONS.len() as u32, VERSION - 1);
    }

    #[test]
    fn a_replay_ends_where_the_session_did() {
        let dir = scratch("replay");
        let (start, _) = played(11, 0);
        let (end, actions) = played(11, 80);
        let replay = Replay { start, actions };
        assert_eq!(replay.run(), end);
        save_replay(&dir, &replay).unwrap();
        assert_eq!(load_replay(&dir).unwrap().run(), end);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_forgiving_save_at_the_death_screen_can_still_wake_the_same_looter() {
        let dir = scratch("pending-rescue");
        let (mut world, _) = played(5, 3);
        world.set_forgiving(true);
        world.qa_die("a fall");
        record_death(&dir, &world).unwrap();
        let header = peek(&dir).unwrap();
        assert!(header.can_continue());
        assert!(header.line().contains("awaits rescue"));
        let mut loaded = load(&dir).unwrap();
        assert!(loaded.death().is_some());
        loaded.wake_spared();
        world.wake_spared();
        assert_eq!(loaded, world);
        save(&dir, &loaded).unwrap();
        let alive = peek(&dir).unwrap();
        assert!(alive.can_continue() && alive.dead_of.is_none());
        assert_eq!(alive.looter, header.looter);
        assert_eq!(bones(&dir).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_dead_are_saved_at_once_and_stay_dead() {
        let dir = scratch("death");
        let (mut world, _) = played(5, 3);
        record_death(&dir, &world).unwrap();
        assert_eq!(bones(&dir).unwrap(), [], "the living leave no bones");

        world.die("a fall".to_string(), &mut Vec::new());
        record_death(&dir, &world).unwrap();
        record_death(&dir, &world).unwrap();
        let all = bones(&dir).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(
            (all[0].name.as_str(), all[0].cause.as_str()),
            ("Ansa", "a fall")
        );
        assert!(
            all[0].carried.iter().any(|n| n.contains("dagger")),
            "{:?}",
            all[0].carried
        );

        let header = peek(&dir).unwrap();
        assert_eq!(header.dead_of.as_deref(), Some("a fall"));
        assert!(!header.can_continue());
        assert!(load(&dir).unwrap().death().is_some());

        forget(&dir).unwrap();
        assert_eq!(load(&dir).unwrap_err(), SaveError::Missing);
        assert_eq!(bones(&dir).unwrap().len(), 1, "the bones stay");
        let _ = fs::remove_dir_all(&dir);
    }
}
