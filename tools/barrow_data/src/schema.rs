//! The shapes of the files under `data/`. Every type here deserializes
//! straight from RON with serde, so the game's own loader can lift these
//! definitions as they are.
//!
//! Cross-file references (a district naming a stamp set, a creature, a kind
//! of grave good) are plain snake_case strings. `check.rs` resolves them.

use serde::Deserialize;

// ---------------------------------------------------------------- stamps

/// One file under `data/stamps/`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StampSet {
    /// Matches the file name without `.ron`.
    pub id: String,
    pub description: String,
    pub stamps: Vec<Stamp>,
}

/// A hand-drawn chamber. The generator rotates and mirrors it, joins some of
/// its exits to corridors or neighbours, and walls up the rest.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stamp {
    /// Unique across every stamp set.
    pub id: String,
    /// What the looter's map and rumours call this kind of room.
    pub name: String,
    pub role: Role,
    /// Lowest and highest district tier this stamp may appear in.
    #[serde(default = "all_tiers")]
    pub tiers: (u8, u8),
    /// Relative chance among stamps of the same role. Ten is ordinary.
    #[serde(default = "default_weight")]
    pub weight: u32,
    /// Burial ranks this chamber suits. Empty for rooms that hold no burial.
    #[serde(default)]
    pub ranks: Vec<Rank>,
    /// The ground under furniture and sockets.
    #[serde(default)]
    pub ground: Ground,
    #[serde(default = "yes")]
    pub rotate: bool,
    #[serde(default = "yes")]
    pub mirror: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    /// One character per tile. See `data/stamps/README.md` for the legend.
    /// Short rows are padded with blanks on the right.
    pub rows: Vec<String>,
}

fn all_tiers() -> (u8, u8) {
    (1, 5)
}
fn default_weight() -> u32 {
    10
}
fn yes() -> bool {
    true
}

/// What a layout recipe uses a stamp for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Role {
    /// Where a way down from the level above lands. Holds a `<`.
    Entry,
    /// A large room where several corridors meet. Three exits or more.
    Hall,
    /// A room that is itself a route: gallery, colonnade, causeway.
    Passage,
    /// An ordinary room: store, cell, guard room, workshop.
    Chamber,
    /// A small side tomb hung on a spine corridor. One way in.
    Cell,
    /// A burial chamber with room to walk around the dead.
    Tomb,
    /// A tomb whose burial lies behind a bricked wall, a secret door, a
    /// portcullis or rubble.
    Vault,
    /// A room built around an altar.
    Shrine,
    /// Holds a `>`: a place a shaft, stair or pit to the next level may go.
    Descent,
    /// Holds an `@`: reserved for a boss, a puzzle or an authored tomb.
    Lair,
}

impl Role {
    pub const ALL: [Role; 10] = [
        Role::Entry,
        Role::Hall,
        Role::Passage,
        Role::Chamber,
        Role::Cell,
        Role::Tomb,
        Role::Vault,
        Role::Shrine,
        Role::Descent,
        Role::Lair,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Rank {
    Commoner,
    Freeholder,
    Warrior,
    Priest,
    Noble,
    Royal,
}

impl Rank {
    pub const ALL: [Rank; 6] = [
        Rank::Commoner,
        Rank::Freeholder,
        Rank::Warrior,
        Rank::Priest,
        Rank::Noble,
        Rank::Royal,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Ground {
    #[default]
    Paved,
    Earth,
}

// -------------------------------------------------------------- districts

/// One file under `data/districts/`: everything that makes a maze district
/// of this theme look, fight and pay the way it does.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistrictTheme {
    /// Matches the file name without `.ron`.
    pub id: String,
    pub name: String,
    /// One line for the map legend and for rumours.
    pub summary: String,
    pub tiers: (u8, u8),
    /// Relative chance when themes are dealt to districts.
    pub weight: u32,
    /// Most districts of this theme in one field.
    pub max_per_field: u8,
    /// Stamp sets the carver draws from, most specific first.
    pub stamp_sets: Vec<String>,
    pub layout: Layout,
    /// Fewest and most rooms carved into a district of this theme, not
    /// counting side crypts.
    pub rooms: (u16, u16),
    /// Fewest and most side crypts: `Cell` stamps hung on corridors.
    pub side_crypts: (u16, u16),
    /// Fewest and most `Lair` stamps set aside for bosses, puzzles, faction
    /// lairs and authored tombs.
    pub lairs: (u8, u8),
    /// Rooms that must exist before the rest are dealt by `role_shares`.
    pub required: Vec<(Role, u8)>,
    /// Relative chance of each role for the remaining rooms.
    pub role_shares: Vec<(Role, u32)>,
    /// The great works set down before the corridors are cut.
    pub works: WorkShares,
    pub corridors: Corridors,
    pub ground: Ground,
    /// Art keys the front end maps to tiles.
    pub wall_style: String,
    pub floor_style: String,
    pub rules: ThemeRules,
    /// Relative chance of each burial rank for the tombs of this district.
    pub ranks: Vec<(Rank, u32)>,
    pub tomb_states: TombStates,
    pub contents: ContentShares,
    pub wandering: WanderingShares,
    /// Who answers a wandering check or sits in a room that rolled an
    /// occupant.
    pub creatures: Vec<CreatureEntry>,
    /// Multipliers, in percent, on the grave good type table. 100 is no
    /// change. Types left out stay at 100.
    pub loot_bias: Vec<(String, u32)>,
    /// Relative chance of each trap family.
    pub traps: Vec<(String, u32)>,
    /// Multipliers, in percent, on the gate table for links that leave this
    /// district. Gates left out stay at 100.
    pub gate_bias: Vec<(String, u32)>,
    /// What the dressing socket `d` and empty rooms are furnished with.
    pub dressing: Vec<Dressing>,
    /// Wandering results that are no fight: a sound, a draught, a mark.
    pub signs: Vec<String>,
    /// Shown in the log the first time the looter enters the district.
    pub arrival: Vec<String>,
    pub names: NameParts,
    pub rumours: Vec<Rumour>,
}

/// How rooms are arranged. Each recipe is described in
/// `data/districts/README.md`. Lengths are in tiles.
#[derive(Debug, Clone, Deserialize)]
pub enum Layout {
    /// Parallel spine corridors with side tombs hung on both sides and
    /// cross corridors between them.
    Spine {
        spines: (u8, u8),
        /// Wall tiles between neighbouring cells along a spine. Zero means
        /// they share a wall.
        cell_gap: (u8, u8),
        /// Tiles along a spine between one cross corridor and the next.
        cross_every: (u8, u8),
    },
    /// Long parallel galleries joined at their ends and at a few
    /// crossings, like the teeth of a comb.
    Galleries {
        galleries: (u8, u8),
        length: (u8, u8),
        crossings: (u8, u8),
    },
    /// A hall in the middle, rooms around it on short corridors.
    HallAndRooms { halls: (u8, u8), reach: (u8, u8) },
    /// A ring corridor around a core, rooms on both sides of the ring.
    Ring { rings: (u8, u8), radius: (u8, u8) },
    /// A processional axis from a forehall to a sanctum, with side rooms
    /// mirrored across it.
    Axial {
        axis_length: (u8, u8),
        side_pairs: (u8, u8),
    },
    /// Islands of dry rooms in standing water, joined by causeways.
    Causeways {
        /// Share of the district's open ground that is water, in percent.
        water: (u8, u8),
        /// Share of that water that is too deep to wade, in percent.
        deep: (u8, u8),
    },
    /// A broad avenue with a few great tombs, each behind its own
    /// forecourt.
    Courts {
        avenue_width: (u8, u8),
        courts: (u8, u8),
    },
    /// Wandering tunnels and caves with built rooms set into them.
    CaveWalk {
        /// Share of the district dug out, in percent.
        dug: (u8, u8),
        /// Share of tunnels that end blind, in percent.
        dead_ends: (u8, u8),
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corridors {
    /// Width in tiles of ordinary corridors and of the district's main way.
    pub width: u8,
    pub main_width: u8,
    /// Share of corridor ends left blind, in percent.
    pub dead_ends: u8,
    /// Share of corridors cut on the diagonal, in percent.
    pub diagonal: u8,
}

/// Which great works a district has.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkShares {
    /// Fewest and most of them. A large district gets one more.
    pub count: (u8, u8),
    /// Relative chance of each kind.
    pub kinds: Vec<(WorkKind, u32)>,
    /// Share of such districts, in percent, whose corridors run from one
    /// work to the next and follow no recipe.
    pub woven: u32,
    /// People lived in them, and few are buried.
    #[serde(default)]
    pub living: bool,
}

/// A kind of great work. `data/districts/README.md` says what each is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum WorkKind {
    Street,
    Star,
    GreatHall,
    Comb,
    Catacomb,
    Block,
    Enfilade,
    Nested,
    Cloister,
    Procession,
    Warren,
    Cruciform,
    Rotunda,
}

/// Numbers that change how the game plays inside the district. Percent
/// values use 100 for no change.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeRules {
    /// How far noise carries.
    pub noise_carry: u32,
    /// How fast torches and lamps burn.
    pub light_burn: u32,
    /// Dread gained from each source of dread.
    pub dread_gain: u32,
    /// Chance in percent of the wandering check made every 50 turns, before
    /// the district's alarm is added.
    pub wander_base: u32,
    /// Chance in percent, per ten turns, that an open flame gutters out.
    pub gutter_chance: u32,
    /// Chance in percent that digging or breaking brings down more roof.
    pub collapse_chance: u32,
    /// Share of the district's braziers found burning, in percent.
    pub lit_braziers: u32,
}

/// Shares in percent of quiet, restless and plundered tombs at the theme's
/// lowest tier, and how many points move from quiet to restless for each
/// tier above it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TombStates {
    pub quiet: u32,
    pub restless: u32,
    pub plundered: u32,
    pub restless_per_tier: u32,
}

/// The room content table, in percent. Must add up to 100.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentShares {
    pub empty: u32,
    pub goods: u32,
    pub trap: u32,
    pub trap_goods: u32,
    pub occupant: u32,
    pub occupant_goods: u32,
    pub occupant_trap_goods: u32,
    pub feature: u32,
    pub plundered: u32,
}

impl ContentShares {
    pub fn total(&self) -> u32 {
        self.empty
            + self.goods
            + self.trap
            + self.trap_goods
            + self.occupant
            + self.occupant_goods
            + self.occupant_trap_goods
            + self.feature
            + self.plundered
    }
    /// Share of rooms with something that fights.
    pub fn fights(&self) -> u32 {
        self.occupant + self.occupant_goods + self.occupant_trap_goods
    }
    /// Share of rooms with something worth carrying.
    pub fn pays(&self) -> u32 {
        self.goods + self.trap_goods + self.occupant_goods + self.occupant_trap_goods
    }
}

/// The wandering result table, in percent. Must add up to 100.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WanderingShares {
    pub creature: u32,
    pub sign: u32,
    pub creature_tier_up: u32,
    pub looters: u32,
    pub whisperer: u32,
    pub faction_patrol: u32,
}

impl WanderingShares {
    pub fn total(&self) -> u32 {
        self.creature
            + self.sign
            + self.creature_tier_up
            + self.looters
            + self.whisperer
            + self.faction_patrol
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureEntry {
    pub id: String,
    pub weight: u32,
    /// Lowest and highest district tier at which this entry is used.
    #[serde(default = "tier_one")]
    pub from_tier: u8,
    #[serde(default = "tier_five")]
    pub to_tier: u8,
    /// What the theme calls it, when that differs from the roster name.
    #[serde(default)]
    pub local_name: Option<String>,
}

fn tier_one() -> u8 {
    1
}
fn tier_five() -> u8 {
    5
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dressing {
    pub id: String,
    /// The examine text.
    pub text: String,
    pub weight: u32,
    pub place: DressingPlace,
    /// Whether loose goods can be found on or in it.
    #[serde(default)]
    pub holds_goods: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum DressingPlace {
    /// Stands on a `d` socket or a free floor tile and blocks the tile.
    Floor,
    /// Lies on the floor and can be walked over.
    Litter,
    /// Hangs on or is cut into a wall next to a floor tile.
    Wall,
}

/// District names are drawn as "the {adjective} {noun}".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameParts {
    pub adjectives: Vec<String>,
    pub nouns: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rumour {
    /// May use `{district}` for the district's drawn name, `{way}` for the
    /// compass direction from the first entrance and `{mound}` for the
    /// nearest mound that leads down.
    pub text: String,
    pub truth: Truth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Truth {
    /// Sold only where the field makes it true.
    True,
    /// Never true of this theme.
    False,
    /// The camp may sell it either way; the field decides.
    Either,
}

// ----------------------------------------------------------------- fields

/// `data/fields/profiles.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldProfiles {
    /// The rings of the region around the camp, nearest first.
    pub rings: Vec<Ring>,
    pub profiles: Vec<FieldProfile>,
}

/// A band of the region at one distance from the looters' camp. The ring a
/// field lies in decides how deadly it is; its profile decides its shape.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ring {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// Lowest and highest district tier of a maze in this ring.
    pub tiers: (u8, u8),
    /// Added to the tier of every surface crypt in this ring.
    pub crypt_tier_bonus: u8,
    /// Whether a maze here may deal a theme again past its
    /// `max_per_field` when the themes of its tiers run out, as the
    /// generator does: the deep rings beyond the far ring.
    #[serde(default)]
    pub themes_repeat: bool,
}

/// The size and counts of one kind of field. All levels of a field share
/// the same grid.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldProfile {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// How many fields in ten are of this kind. Zero for a kind the region
    /// places by hand.
    pub weight: u32,
    /// The region holds exactly one field of this kind.
    #[serde(default)]
    pub one_per_region: bool,
    /// Lies on the open moor and is never dealt to a region as a field.
    #[serde(default)]
    pub open_country: bool,
    /// Rings it may lie in, by id.
    pub rings: Vec<String>,
    /// Width and height in tiles.
    pub size: (u16, u16),
    /// Tiles of bog and reeds around the edge of the surface.
    pub margin: u16,
    pub mounds: (u16, u16),
    /// Fewest tiles between the footprints of two mounds.
    pub mound_spacing: u16,
    /// Share in percent of each mound size, by its id in `mounds.ron`.
    pub mound_sizes: Vec<(String, u32)>,
    /// Sockets for authored tombs, in great barrows and in the maze.
    pub authored_sockets: (u8, u8),
    /// The maze under the field. `None` for a field of crypts only.
    pub maze: Option<Maze>,
}

/// The maze level of a field.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Maze {
    /// Mounds that lead down into the maze.
    pub entrances: (u8, u8),
    /// Side of one cell of the coarse district grid, in tiles.
    pub district_cell: u16,
    pub districts: (u8, u8),
    /// Links added on top of the spanning tree, in percent of its links.
    pub extra_links: (u8, u8),
    /// Secret links between neighbouring rooms of different districts.
    pub secret_links: (u8, u8),
    /// The whole maze must land inside this many rooms, and this many side
    /// crypts on top of them.
    pub rooms: (u16, u16),
    pub side_crypts: (u16, u16),
    /// Fewest loops in the district graph and the corridors together.
    pub min_loops: u8,
    /// Walking distance in tiles from the first entrance inside which no
    /// room of tier 4 or more may lie.
    pub safe_radius: u16,
    /// Whether the deep, the level under the maze, is generated beneath
    /// the far districts.
    pub deep: bool,
}

/// `data/fields/mounds.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mounds {
    /// The stamp set crypts are built from.
    pub stamp_set: String,
    pub sizes: Vec<MoundSize>,
    pub states: Vec<MoundState>,
    /// Other ways in, for a looter without the usual tool or the patience.
    pub other_ways: Vec<OtherWay>,
}

/// A way into a mound besides the one its state gives.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OtherWay {
    pub id: String,
    pub name: String,
    /// Mound sizes and states it can be used on, by id.
    pub sizes: Vec<String>,
    pub states: Vec<String>,
    pub steps: Vec<EntryStep>,
    /// Chance in percent that the work brings the roof down on the first
    /// chamber, turning its goods to the collapsed condition.
    pub collapse_chance: u32,
    /// Shown when the looter weighs the choice.
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoundSize {
    pub id: String,
    pub name: String,
    /// Smallest and largest footprint on the surface, width by height.
    pub footprint: ((u8, u8), (u8, u8)),
    pub chambers: (u8, u8),
    /// The first chamber, under the way in.
    pub entry: Role,
    /// Relative chance of each role for the other chambers.
    pub chamber_roles: Vec<(Role, u32)>,
    /// Relative chance of each burial rank for the mound's chief burial.
    pub ranks: Vec<(Rank, u32)>,
    /// District tier whose tables the crypt rolls on, lowest and highest.
    pub tiers: (u8, u8),
    /// Chance in percent that a mound of this size may be chosen to lead
    /// down into the maze.
    pub may_lead_down: u32,
    /// Chance in percent that it holds a socket for a boss, a puzzle or an
    /// authored tomb.
    pub lair_chance: u32,
    pub examine: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoundState {
    pub id: String,
    pub name: String,
    /// Share of all mounds, in percent.
    pub share: u32,
    /// False for a mound with nothing under it: a marker stone, or a
    /// heap the dead were never laid in. It has no entry steps.
    #[serde(default = "yes")]
    pub has_crypt: bool,
    /// What it takes to get in, in order.
    pub entry_steps: Vec<EntryStep>,
    /// Shares in percent of quiet, restless and plundered burials inside.
    pub tombs: (u32, u32, u32),
    /// Multiplier in percent on the value of the goods inside.
    pub goods_value: u32,
    /// Whether traps inside are still armed.
    pub traps_armed: bool,
    /// Lowest and highest condition of metal goods, as named in entity.rs.
    pub condition: (String, String),
    /// What the looter reads from outside.
    pub tell: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryStep {
    pub obstacle: String,
    pub tool: Option<String>,
    pub skill: Option<String>,
    pub turns: (u32, u32),
    pub noise: Noise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Noise {
    Silent,
    Quiet,
    Medium,
    Loud,
}
