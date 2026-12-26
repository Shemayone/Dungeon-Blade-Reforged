//! Structures (fixed furniture: statues, chests, coffins, doors) and items.

use crate::container::ContainerId;
use crate::geom::GridPos;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct StructureId(pub u32);

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ItemId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum StructureKind {
    Statue,
    Chest,
    Sarcophagus,
    Door,
    /// The slab that seals the way into a mound.
    Capstone,
    /// Earth and turf slumped over an entrance.
    BuriedEntrance,
    /// A doorway bricked shut on purpose.
    BrickedWall,
    /// Fallen stone choking a passage.
    Rubble,
    /// An iron grate dropped across a doorway.
    Portcullis,
    /// A hole straight down to the level below.
    Shaft,
    /// The floor under a shaft.
    ShaftFoot,
    /// A burial urn, lidded: ashes, and what was sent with them.
    Urn,
    /// A wooden coffin with its lid nailed down.
    Coffin,
    /// A recess in the wall where the dead or their goods were set.
    Niche,
    Altar,
    OfferingTable,
    Plinth,
    /// What is left of something that walked and has stopped.
    Remains,
    /// One who came for the same reason you did.
    DeadLooter,
    /// Stones heaped over a looter of this camp, one upright at the head.
    Grave,
    /// One of the camp's people, standing at their place.
    CampFolk(crate::camp::Trader),
    /// A looter who gave the barrows up, by their place among the
    /// camp's retired.
    OldHand(u8),
    /// A tent, stall or wagon of the camp: its top left corner.
    Building(crate::camp::Building),
    /// The rest of a building's footprint.
    BuildingPart,
    /// Something that stands about the camp.
    Prop(crate::camp::Prop),
    /// Where the trail between camp and barrows begins.
    Signpost,
    /// A painted or carved stretch of wall.
    Fresco,
    /// A standing stone slab with writing on it.
    Tablet,
    /// A fire bowl on a stand.
    Brazier,
    /// The seat of the honoured dead.
    Throne,
    /// A door made to look like wall. Hidden until found, and then a door.
    SecretDoor,
    /// A loose flagstone with a hollow under it. Hidden until found.
    Flagstone,
    /// What the dead and the years leave in a room.
    Dressing(Dressing),
    /// What stands on the field between the mounds.
    Scenery(Scenery),
    /// A heap of stones that marks something and covers nothing.
    MarkerStones,
    /// A timber post holding up a bad roof. Knock it out and the roof
    /// comes down.
    CeilingProp,
    /// The stone that drops in the doorway of a lord's hall.
    Slab,
    /// The vessel that holds the name of a hand of the lich.
    Phylactery,
    /// The one stone door of a vault that opens to an answer.
    VaultSeal,
    /// The iron grate of a vault worked by levers.
    VaultGate,
    /// An iron lever in a slot in the wall.
    Lever,
    /// A statue on a drum that turns.
    PivotStatue,
    /// A floor of small stones with a line run through it.
    Mosaic,
    /// A name-sign cut in a wall.
    Carving,
    /// A bronze ear in a wall, with a bowl under it, that a ghost speaks
    /// through.
    BronzeEar,
    /// A bound box that opens to an answer.
    Reliquary,
    /// A beam on a post with a pan to be brought level.
    Scales,
    /// A Sealkeepers' stone set in a mound's mouth, or being set.
    KeepersSeal,
    /// The black slab over the stair down to the deep, until the way down
    /// opens and it splits.
    DeepSeal,
    /// One of the four pillars of the Wyrm's hall that hold its roof up,
    /// marked in red by the keepers. Broken, it is a stump.
    MarkedPillar,
    /// An anchor of the Wyrm's rite: an iron spike in the floor of its
    /// hall, bound in red cord, hidden until found. Broken, it is open.
    RiteAnchor,
    /// The chains that hold the princess to the rock. Struck off, open.
    Chains,
    /// One of the old diggers' six chalked boards on a stake, along the
    /// way into the first field (part 14e). The number is its tip.
    DiggersTip(u8),
    /// A coffin of the couple's tomb, or the bride's own (`vergevil.rs`).
    Bridal(crate::vergevil::Bed),
    /// The people below, and what stands in their two rooms (`below.rs`).
    Dweller(crate::below::Dweller),
    /// The two who died over the castle gate (`gate.rs`).
    Fallen(crate::gate::Fallen),
    /// A dead animal (`wildlife.rs`). base_turns is the day it fell.
    Carcass(crate::wildlife::Carcass),
    /// A piece of the stone circle or the ruined tower (`landmarks.rs`).
    Landmark(crate::landmarks::Fixture),
    /// Whoever a job of the village leads to (`jobs.rs`).
    Sought(crate::jobs::Sought),
    /// A Bronze Age grave: a pit packed with earth and stones, to be dug
    /// out (`remains.rs`).
    PitGrave,
    /// A fire or a lean-to of the looter's own (`bushcraft.rs`).
    Raised(crate::bushcraft::Raised),
    /// A small place of the open country (`spots.rs`).
    Spot(crate::spots::Spot),
    /// A piece of a household out in the country (`homes.rs`).
    Home(crate::homes::HomePart),
}

/// Small things that dress a chamber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Dressing {
    Bones,
    Candles,
    Web,
    OrganJars,
    /// What the Wyrm lies on.
    Hoard,
    /// Where an old shaft came down, choked with earth since.
    OldShaft,
}

/// What grows and stands on the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Scenery {
    StandingStone,
    CarvedStone,
    Bush,
    DeadTree,
    Reeds,
    /// Something worth picking (`wayside.rs`).
    Herb(crate::wayside::Plant),
}

impl StructureKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Statue => "statue",
            Self::Chest => "chest",
            Self::Sarcophagus => "sarcophagus",
            Self::Door => "door",
            Self::Capstone => "capstone",
            Self::BuriedEntrance => "buried entrance",
            Self::BrickedWall => "bricked wall",
            Self::Rubble => "rubble",
            Self::Portcullis => "portcullis",
            Self::Shaft => "shaft",
            Self::ShaftFoot => "foot of the shaft",
            Self::Urn => "urn",
            Self::Coffin => "coffin",
            Self::Niche => "niche",
            Self::Altar => "altar",
            Self::OfferingTable => "offering table",
            Self::Plinth => "plinth",
            Self::Remains => "remains",
            Self::DeadLooter => "dead looter",
            Self::Grave => "grave",
            Self::CampFolk(trader) => trader.name(),
            Self::OldHand(_) => "old hand",
            Self::Building(building) => building.name(),
            Self::BuildingPart => "wall",
            Self::Prop(prop) => prop.name(),
            Self::Signpost => "signpost",
            Self::Fresco => "fresco",
            Self::Tablet => "tablet",
            Self::Brazier => "brazier",
            Self::Throne => "throne",
            Self::SecretDoor => "secret door",
            Self::Flagstone => "loose flagstone",
            Self::Dressing(Dressing::Bones) => "heap of bones",
            Self::Dressing(Dressing::Candles) => "candle stubs",
            Self::Dressing(Dressing::Web) => "web",
            Self::Dressing(Dressing::OrganJars) => "organ jars",
            Self::Dressing(Dressing::Hoard) => "hoard",
            Self::Dressing(Dressing::OldShaft) => "fallen shaft",
            Self::Scenery(Scenery::StandingStone) => "standing stone",
            Self::Scenery(Scenery::CarvedStone) => "carved stone",
            Self::Scenery(Scenery::Bush) => "thorn bush",
            Self::Scenery(Scenery::DeadTree) => "dead tree",
            Self::Scenery(Scenery::Reeds) => "reeds",
            Self::Scenery(Scenery::Herb(plant)) => &plant.words().name,
            Self::MarkerStones => "marker stones",
            Self::CeilingProp => "ceiling prop",
            Self::Slab => "stone slab",
            Self::Phylactery => "black jar",
            Self::VaultSeal => "vault door",
            Self::VaultGate => "vault grate",
            Self::Lever => "lever",
            Self::PivotStatue => "statue",
            Self::Mosaic => "mosaic",
            Self::Carving => "carving",
            Self::BronzeEar => "bronze ear",
            Self::Reliquary => "reliquary",
            Self::Scales => "scales",
            Self::KeepersSeal => "keepers' seal",
            Self::DeepSeal => "sealed stair",
            Self::MarkedPillar => "marked pillar",
            Self::RiteAnchor => "anchor of the rite",
            Self::Chains => "chains",
            Self::DiggersTip(_) => "chalked board",
            Self::Bridal(crate::vergevil::Bed::His) => "husband's coffin",
            Self::Bridal(crate::vergevil::Bed::Hers) => "wife's coffin",
            Self::Bridal(crate::vergevil::Bed::Planks) => "plank coffin",
            Self::Dweller(who) => who.name(),
            Self::Fallen(who) => who.name(),
            Self::Carcass(what) => what.name(),
            Self::Landmark(piece) => piece.name(),
            Self::Home(piece) => piece.name(),
            Self::Sought(what) => what.name(),
            Self::PitGrave => &crate::remains::words().pit_name,
            Self::Raised(what) => what.name(),
            Self::Spot(spot) => spot.name(),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Statue => "A marble statue, depicting a king from the past.",
            Self::Chest => "A wooden treasure chest. Who knows what it holds?",
            Self::Sarcophagus => "An old stone coffin.",
            Self::Door => "A wooden door.",
            Self::Capstone => "A slab the width of the passage, set in clay by those who meant it to stay.",
            Self::BuriedEntrance => "The mound has slumped over its own door. There is a way in under the earth, for whoever digs.",
            Self::BrickedWall => "A doorway bricked shut. The mortar is newer than the wall around it.",
            Self::Rubble => "Fallen stone and earth, floor to roof.",
            Self::Portcullis => "An iron grate, dropped long ago. You can see through it.",
            Self::Shaft => "A hole, straight down into the dark.",
            Self::ShaftFoot => "The shaft opens overhead.",
            Self::Urn => "A lidded urn of fired clay, heavy with ash. It could be opened here, carried out whole, or broken.",
            Self::Coffin => "A wooden coffin gone grey with age. The lid is pegged down and will have to be pried.",
            Self::Niche => "A recess cut into the wall, shoulder high, for the dead and their goods.",
            Self::Altar => "A block of dressed stone, stained dark on top.",
            Self::OfferingTable => "A low stone table where the living left food and gifts for the dead.",
            Self::Plinth => "A waist-high block made to hold one thing up to be seen.",
            Self::Remains => "Bones and rags, lying where they fell.",
            Self::DeadLooter => "A looter, some seasons dead, still wearing a pack.",
            Self::Grave => "Stones heaped the length of a body, the flattest set upright at the head. Somebody took the time.",
            Self::CampFolk(trader) => &trader.person().examine,
            Self::OldHand(_) => "A looter who gave the barrows up and stayed. The pack is gone and the squint is not. They sit with the old diggers now and talk for their drink.",
            Self::Building(_) | Self::BuildingPart => "Canvas, rope and green timber. Nothing in this camp was built to last longer than the barrows do.",
            Self::Prop(_) => "It belongs to the camp.",
            Self::Signpost => "A post with a board nailed to it, where the trail begins. One way lie the barrows, the other way a fire and a bed.",
            Self::Fresco => "Figures in ochre and soot walk the length of the wall, carrying things to someone seated.",
            Self::Tablet => "A slab set upright and cut with rows of marks. Whoever lies here wanted it known.",
            Self::Brazier => "A bronze bowl on three legs, black inside. It has not held a fire in a long time.",
            Self::Throne => "A high seat of stone, worn smooth on the arms.",
            Self::SecretDoor => "A door faced with stone, made to pass for wall.",
            Self::Flagstone => "One flagstone sits a finger higher than its neighbours, and rocks.",
            Self::Dressing(Dressing::Bones) => "Bones, swept into a heap by someone or something.",
            Self::Dressing(Dressing::Candles) => "Stubs of tallow candle, burned down where mourners left them.",
            Self::Dressing(Dressing::Web) => "Grey web, thick as cloth, from wall to wall.",
            Self::Dressing(Dressing::OrganJars) => "Squat jars with heads for lids, sealed with wax. What was taken out of the dead went into these.",
            Self::Dressing(Dressing::Hoard) => &crate::depths::words().hoard_examine,
            Self::Dressing(Dressing::OldShaft) => &crate::depths::words().shaft_examine,
            Self::Scenery(Scenery::StandingStone) => "A stone taller than you, set on end by people who are under the mounds now.",
            Self::Scenery(Scenery::CarvedStone) => "A standing stone cut with rings and cups. The cuts are full of lichen.",
            Self::Scenery(Scenery::Bush) => "Blackthorn, all spikes. Go round.",
            Self::Scenery(Scenery::DeadTree) => "A tree the marsh killed and left standing.",
            Self::Scenery(Scenery::Reeds) => "Reeds, head high. The ground under them is not ground.",
            Self::Scenery(Scenery::Herb(plant)) => &plant.words().look,
            Self::Phylactery => "A jar of black stone no bigger than a head, sealed with lead, in a hollow under the floor. It is colder than the stone round it, and something is cut into the seal that your eye will not stay on.",
            Self::Slab => "A slab of dressed stone as thick as your arm is long, dropped from a slot in the lintel. It fills the doorway from side to side.",
            Self::CeilingProp => "A black timber post wedged under a cracked lintel by whoever dug here last. The roof above it is held up by this and by nothing else.",
            Self::VaultSeal => "A door of one stone, fitted so close that a knife would not go in beside it. There is no ring, no latch and no keyhole.",
            Self::VaultGate => "A grate of black iron bars as thick as a wrist, let down in grooves cut for it. Chains run up from it into the roof.",
            Self::Lever => "An iron lever as long as a forearm, standing in a slot in the wall. Something heavy hangs on the far end of it.",
            Self::PivotStatue => "A robed figure of grey stone, a little over life size, standing on a drum set in a ring of worn stone. The drum turns.",
            Self::Mosaic => "A floor of small stones, black, white and red, in a pattern of knots. One line of darker stones runs straight through all of it.",
            Self::Carving => "A sign cut deep in the wall inside a ring, the way the old people wrote a name.",
            Self::BronzeEar => "A bronze ear the size of a shield, set into the wall, with a bowl cut in the stone under it.",
            Self::Reliquary => "A box of black wood bound in bronze, with no lock that you can see.",
            Self::Scales => "A bronze beam on a post of stone, with a pan hanging from one end.",
            Self::KeepersSeal => &crate::keepers::words().seal_examine,
            Self::DeepSeal => &crate::depths::words().seal_examine,
            Self::MarkedPillar => &crate::depths::words().ways.pillar_examine,
            Self::RiteAnchor => &crate::depths::words().ways.anchor_examine,
            Self::Chains => &crate::depths::words().steal.chains_examine,
            Self::Dweller(who) => who.examine(),
            Self::Fallen(who) => who.examine(),
            Self::Carcass(what) => what.examine(),
            Self::Landmark(piece) => piece.examine(),
            Self::Home(piece) => piece.examine(),
            Self::Sought(what) => what.examine(),
            Self::PitGrave => &crate::remains::words().pit_look,
            Self::Raised(what) => what.examine(),
            Self::Spot(spot) => spot.examine(),
            Self::Bridal(_) => "One of three coffins that ought to have been two.",
            Self::DiggersTip(_) => "A stake driven into the turf with a board nailed to it, chalked over by one of the old diggers for those who come after.",
            Self::MarkerStones => "A heap of stones with no kerb and no lintel, set where three paths meet. It marks something. It may not cover anything.",
        }
    }

    /// Whether the structure can be opened and closed.
    pub fn is_openable(self) -> bool {
        matches!(
            self,
            Self::Chest | Self::Door | Self::Sarcophagus | Self::Coffin | Self::Urn
        )
    }

    /// A thing with goods lying on it or in it in plain view: they can
    /// be taken without opening anything.
    pub fn is_surface(self) -> bool {
        matches!(
            self,
            Self::Statue
                | Self::Niche
                | Self::Altar
                | Self::OfferingTable
                | Self::Plinth
                | Self::Remains
                | Self::DeadLooter
                | Self::Flagstone
                | Self::Dressing(Dressing::OrganJars)
                | Self::BronzeEar
                | Self::Scales
        )
    }

    /// Where the dead themselves lie: opening or emptying one is what
    /// wakes its owner.
    pub fn is_burial(self) -> bool {
        matches!(
            self,
            Self::Sarcophagus | Self::Coffin | Self::Urn | Self::Niche | Self::PitGrave
        )
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Chest => Some((8, 6)),
            Self::Sarcophagus | Self::PitGrave => Some((6, 3)),
            Self::Coffin => Some((4, 2)),
            Self::Urn | Self::Niche => Some((2, 2)),
            // An altar takes a row of five gifts.
            Self::Altar => Some((5, 2)),
            Self::OfferingTable => Some((3, 2)),
            // A statue wears one thing; a plinth shows one.
            Self::Statue => Some((1, 1)),
            Self::Plinth => Some((4, 2)),
            Self::Remains => Some((3, 2)),
            Self::DeadLooter => Some((6, 5)),
            Self::Flagstone | Self::Dressing(Dressing::OrganJars) => Some((2, 2)),
            // The bowl under an ear takes one thing; a pan takes two
            // bowls side by side.
            Self::BronzeEar => Some((2, 2)),
            Self::Reliquary => Some((4, 3)),
            Self::Scales => Some((4, 3)),
            _ => None,
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum OpenState {
    #[default]
    Closed,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Structure {
    pub kind: StructureKind,
    pub state: OpenState,
    pub damage: u32,
    pub pos: GridPos,
    pub container: Option<ContainerId>,
    pub stuck: Stuck,
    /// Smashed open: it will not shut again.
    pub broken: bool,
    /// Turns of work put into it so far. Work done stays done.
    pub work_done: u32,
    /// Turns of work it takes in all, set by the check that began the
    /// work. Zero until someone begins.
    pub work_total: u32,
    /// For what varies from one to the next (how deep an entrance is
    /// buried): the base turns of work. Zero means the usual.
    pub base_turns: u32,
    /// The rope tied off at a shaft.
    pub rope: Option<ItemId>,
    /// Not yet found: a niche plastered over. It is not drawn and
    /// nothing can be done with it until a search turns it up.
    pub hidden: bool,
    /// Carried off or smashed: it no longer stands anywhere.
    pub gone: bool,
    /// Who lies here, until the lid first comes off and the goods are
    /// rolled.
    pub burial: Option<crate::loot::Burial>,
    /// A false bottom nobody has found yet.
    pub cache: Option<crate::loot::Burial>,
    /// Locked: it wants its key, picks, or breaking.
    pub locked: bool,
    /// A door with a spike driven under it.
    pub spiked: bool,
}

/// Whether a door is swollen or rusted shut and must be forced.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Stuck {
    #[default]
    No,
    /// Stuck, but the looter has not tried it yet.
    Unknown,
    /// Stuck, and known to be.
    Known,
}

impl Structure {
    /// Whether this structure stops actors from entering its cell: shut
    /// ways, holes, the camp's people and buildings, and the heavy
    /// furniture of the dead.
    pub fn blocks_movement(&self) -> bool {
        match self.kind {
            StructureKind::Door
            | StructureKind::Capstone
            | StructureKind::BuriedEntrance
            | StructureKind::BrickedWall
            | StructureKind::Rubble
            | StructureKind::SecretDoor
            | StructureKind::Slab
            | StructureKind::VaultSeal
            | StructureKind::VaultGate
            | StructureKind::KeepersSeal
            | StructureKind::DeepSeal
            | StructureKind::MarkedPillar
            | StructureKind::Portcullis => self.state == OpenState::Closed,
            StructureKind::MarkerStones => true,
            // Heavy furniture of the dead is stood beside, not on
            // (finding 12): what rises from it climbs out beside the
            // looter.
            // (Where a piece is the only way through, World::is_passable
            // lets it be squeezed past: see furniture.rs.)
            kind if crate::furniture::is_furniture(kind) => !self.gone,
            StructureKind::Scenery(Scenery::Reeds | Scenery::Herb(_)) => false,
            StructureKind::Prop(p) if p.underfoot() => false,
            StructureKind::Scenery(_) => true,
            // Nobody walks onto a hole, or through what filled one.
            StructureKind::Shaft | StructureKind::Dressing(Dressing::OldShaft) => true,
            StructureKind::Dweller(who) => !self.gone && who.stands_in_the_way(),
            StructureKind::Sought(crate::jobs::Sought::Boy) => !self.gone,
            StructureKind::CampFolk(_)
            | StructureKind::OldHand(_)
            | StructureKind::Building(_)
            | StructureKind::BuildingPart
            | StructureKind::Prop(_)
            | StructureKind::Signpost => true,
            StructureKind::Landmark(_) | StructureKind::Home(_) => !self.gone,
            StructureKind::Spot(spot) => spot.is_solid() && !self.gone,
            // Nobody walks through a fire.
            StructureKind::Raised(crate::bushcraft::Raised::Fire) => {
                !self.gone && self.state == OpenState::Open
            }
            _ => false,
        }
    }

    /// Whether it hides what is behind it. A grate and a hole do not.
    pub fn blocks_sight(&self) -> bool {
        if let StructureKind::Landmark(piece) = self.kind {
            return piece.hides() && !self.gone;
        }
        if let StructureKind::Home(piece) = self.kind {
            return piece.hides() && !self.gone;
        }
        self.blocks_movement()
            && !matches!(
                self.kind,
                StructureKind::Raised(_)
                    | StructureKind::Spot(_)
                    | StructureKind::Portcullis
                    | StructureKind::VaultGate
                    | StructureKind::Shaft
                    | StructureKind::DeepSeal
                    | StructureKind::CampFolk(_)
                    | StructureKind::OldHand(_)
                    | StructureKind::Prop(_)
                    | StructureKind::Signpost
                    | StructureKind::Scenery(_)
                    | StructureKind::MarkerStones
                    | StructureKind::Sarcophagus
                    | StructureKind::Chest
                    | StructureKind::Altar
                    | StructureKind::Statue
                    | StructureKind::Throne
                    | StructureKind::Bridal(_)
                    | StructureKind::Dweller(_)
                    | StructureKind::Sought(_)
            )
    }

    /// An obstacle: something in the way that work or a tool gets past.
    pub fn is_obstacle(&self) -> bool {
        matches!(
            self.kind,
            StructureKind::Capstone
                | StructureKind::BuriedEntrance
                | StructureKind::BrickedWall
                | StructureKind::Rubble
                | StructureKind::Portcullis
                | StructureKind::CeilingProp
                | StructureKind::Slab
                | StructureKind::VaultSeal
                | StructureKind::VaultGate
                | StructureKind::KeepersSeal
                | StructureKind::MarkedPillar
                | StructureKind::RiteAnchor
                | StructureKind::Chains
                | StructureKind::PitGrave
        )
    }

    /// How far along the work on it is, from 0 to 1, once begun.
    pub fn progress(&self) -> Option<f32> {
        (self.work_total > 0 && self.state == OpenState::Closed)
            .then_some(self.work_done as f32 / self.work_total as f32)
    }
}

/// Equipment slots of a humanoid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EquipSlot {
    MainHand = 0,
    Head = 1,
    Body = 2,
    Bag = 3,
    OffHand = 4,
    Trinket = 5,
    Legs = 6,
    Feet = 7,
    /// A shirt or a padded jack, beneath what is on the body.
    Under = 8,
    /// A cloak or a surcoat, over it.
    Over = 9,
    Arms = 10,
}

impl EquipSlot {
    pub const COUNT: usize = 11;
    pub const ALL: [EquipSlot; Self::COUNT] = [
        Self::MainHand,
        Self::Head,
        Self::Body,
        Self::Bag,
        Self::OffHand,
        Self::Trinket,
        Self::Legs,
        Self::Feet,
        Self::Under,
        Self::Over,
        Self::Arms,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::MainHand => "Main hand",
            Self::Head => "Head",
            Self::Body => "Body",
            Self::Bag => "Bag",
            Self::OffHand => "Off hand",
            Self::Trinket => "Trinket",
            Self::Legs => "Legs",
            Self::Feet => "Feet",
            Self::Under => "Shirt",
            Self::Over => "Cloak",
            Self::Arms => "Arms",
        }
    }
}

/// Broad group of an item, from the design sheet's columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ItemCategory {
    Weapon,
    Tool,
    Wearable,
    Loot,
    Container,
}

pub use crate::data::ItemDef;

/// Every kind of item. Each has a row in `data/items.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ItemKind {
    Sword,
    Dagger,
    Knife,
    Spear,
    Axe,
    TwoHandedSword,
    TwoHandedAxe,
    Mace,
    TwoHandedMace,
    Bow,
    Shield,
    Torch,
    Handaxe,
    Pickaxe,
    Shovel,
    Scroll,
    OilLamp,
    OilFlask,
    Crowbar,
    Rope,
    Bandage,
    Arrows,
    Chalk,
    Spikes,
    Lockpicks,
    Key,
    AlarmLine,
    /// A crossbow cut out of a trap, to be set down again.
    CrossbowWorks,
    Rations,
    Waterskin,
    HealingDraught,
    Antidote,
    FirePot,
    BogHerbs,
    SpiderGland,
    GraveMold,
    Plank,
    BurialCloth,
    Salt,
    Wax,
    SmallPot,
    BrightOil,
    SmokePot,
    GhostSalt,
    FlaskOfSpirits,
    WeakVenom,
    StrongVenom,
    SleepDust,
    ProbingPole,
    ChainmailCoat,
    ChainmailCoif,
    ChainmailLegs,
    LeatherCap,
    LeatherCoat,
    LeatherLegs,
    LeatherBoots,
    LinenBoots,
    Sandals,
    LinenTunic,
    Coins,
    Chalice,
    Amphora,
    Gem,
    Plate,
    Necklace,
    Ring,
    GemRing,
    GemNecklace,
    Torc,
    Brooch,
    ArmRing,
    Goblet,
    DrinkingHorn,
    Bowl,
    Figurine,
    BurialMask,
    OrganJar,
    BlackJar,
    /// A Sealkeepers' stone, for shutting a mound again.
    SealStone,
    Testament,
    /// One of the sorceress's letters, sealed with red wax.
    Letter,
    Bag,
    Sack,
    Pack,
    Urn,
    /// Iron hooks on a ring, thrown on a rope up a shaft.
    Grapnel,
    /// Pulleys and a hook: quiet lifting, and hauling a pack up a rope.
    BlockAndTackle,
    /// A palm of polished bronze, for looking under a door.
    HandMirror,
    /// A songbird in a wicker cage, that falls quiet before bad air.
    CagedFinch,
    /// A rope gnawed through, in two lengths, until it is spliced.
    PartedRope,
    ArcaneSpellbook,
    BloodSpellbook,
    NecromancySpellbook,
    SpellScroll,
    WoodenMug,
    /// A waterskin set aside for beer until the last serving is gone.
    BeerSkin,
    /// What is left of the bride, in her own cloak (`vergevil.rs`).
    BrideBones,
    /// A cup of blood that never dried, too full to carry (`elven.rs`).
    BurialCup,
    /// A waterskin with a cup of blood in it, and the day it was poured.
    BloodSkin,
    /// One that held blood, until it is washed.
    FoulSkin,
    /// A third of the Dungeon Blade; the fuel is the hand that kept it.
    BladePiece,
    /// The Dungeon Blade as it was forged (`blade.rs`).
    DungeonBlade,
    /// Bound to the looter, and wants blood.
    HungryBlade,
    /// With Radnar in it.
    SpeakingBlade,
    /// One of the fallen in its own cloak. The fuel tells one that walked
    /// from one of ours (`below.rs`).
    WrappedBody,
    /// The gate sergeant's last letter, and the third key to the small
    /// gate (`gate.rs`).
    GateLetter,
    CastleKey,
    /// What a hunter brings back (`wildlife.rs`). The fuel of raw meat is
    /// the day it was cut.
    RawMeat,
    RoastMeat,
    DeerHide,
    BoarHide,
    FoxPelt,
    RabbitSkin,
    /// What grows wild in the open country, and what is made of it
    /// (`wayside.rs`).
    Woundwort,
    Vervain,
    Monkshood,
    PineResin,
    WoundSalve,
    CalmingDraught,
    /// One person's bones, tied up in a cloth (`remains.rs`).
    Bones,
    /// The second lot of grave goods (`oddments.rs`).
    Earrings,
    Earring,
    Hairpin,
    Circlet,
    BeltBuckle,
    CloakChain,
    SealRing,
    WideCuff,
    Anklet,
    CollarPlate,
    ScabbardFittings,
    AmberBeads,
    GlassBeads,
    BonePendant,
    BoneComb,
    IvoryComb,
    BronzeMirror,
    PerfumeBottle,
    GraveLamp,
    CandleHolder,
    IncenseBurner,
    HandBell,
    BoneDice,
    GamingPieces,
    GamingSet,
    ToyHorse,
    FamilyPapers,
    GraveCloth,
    SmallGod,
    IvoryBox,
    LiddedJar,
    // The twelve artifacts
    TitheScales,
    OtterClasp,
    HearthRing,
    LampbearersHelm,
    ReedWhistle,
    SmithKingsNail,
    ReckonersTally,
    QuietHand,
    OldStandfast,
    GravewifesThimble,
    MournersHood,
    CrownOfTheLowDoor,
    /// What is had from the open country and lived on there
    /// (`bushcraft.rs`). Berries, mushrooms, fish and roast meat hold the
    /// day after the one they were got on in `fuel`.
    Firewood,
    Berries,
    Mushrooms,
    RawFish,
    RoastFish,
    SmokedMeat,
    FishingRod,
    ElkHide,
    WolfPelt,
    BearPelt,
    Feathers,
    Snare,
    Honeycomb,
    WithyTrap,
    FurBlanket,
    Fleece,
    /// Cabbages, onions and turnips out of somebody's field.
    FieldGreens,
    // More weapons, and what two of them shoot (`shooting.rs`). The fuel
    // of a crossbow is 1 while there is a bolt in it.
    HornBow,
    LongBow,
    Sling,
    HandCrossbow,
    Crossbow,
    HeavyCrossbow,
    ShortSword,
    LongSword,
    Falchion,
    Estoc,
    GreatSword,
    Pike,
    Halberd,
    Javelin,
    WarHammer,
    Flail,
    Quarterstaff,
    Bolts,
    SlingStones,
    /// A stake for the palisade of the camp, cut and pointed.
    Stake,
    // More to wear, in layers (`clothes.rs`). The fuel of cloth that comes
    // in colours is its dye.
    WoolTunic,
    PaddedJack,
    HideVest,
    Robe,
    StuddedCoat,
    ScaleCoat,
    MailHauberk,
    Cuirass,
    Breastplate,
    WoolCloak,
    DarkCloak,
    FurCloak,
    Surcoat,
    LeatherBracers,
    Armguards,
    MailMittens,
    Gauntlets,
    WoolTrousers,
    HideKilt,
    Greaves,
    LegPlates,
    FurBoots,
    NailedBoots,
    FeltHat,
    WoolHood,
    WolfHood,
    Skullcap,
    NasalHelm,
    HornedHelm,
    CrestedHelm,
    GreatHelm,
    /// Glass with a draught in it. The fuel says which, and how many
    /// (`potions.rs`).
    Vial,
    PotionFlask,
    EmptyVial,
    // Things of use, taken along and used up (`potions.rs`).
    SmellingSalts,
    Splint,
    /// The fuel is the edges it still gives.
    Whetstone,
    /// Shaken out over the floor while the fuel is more than 0.
    Caltrops,
    /// Burns where it is set down, and keeps the dread off.
    WatchCandle,
    ClatterPot,
    Grease,
    ChalkDust,
}

impl ItemKind {
    pub const ALL: &'static [ItemKind] = &[
        ItemKind::Sword,
        ItemKind::Dagger,
        ItemKind::Knife,
        ItemKind::Spear,
        ItemKind::Axe,
        ItemKind::TwoHandedSword,
        ItemKind::TwoHandedAxe,
        ItemKind::Mace,
        ItemKind::TwoHandedMace,
        ItemKind::Bow,
        ItemKind::Shield,
        ItemKind::Torch,
        ItemKind::Handaxe,
        ItemKind::Pickaxe,
        ItemKind::Shovel,
        ItemKind::Scroll,
        ItemKind::OilLamp,
        ItemKind::OilFlask,
        ItemKind::Crowbar,
        ItemKind::Rope,
        ItemKind::Bandage,
        ItemKind::Arrows,
        ItemKind::Chalk,
        ItemKind::Spikes,
        ItemKind::Lockpicks,
        ItemKind::Key,
        ItemKind::AlarmLine,
        ItemKind::CrossbowWorks,
        ItemKind::Rations,
        ItemKind::Waterskin,
        ItemKind::HealingDraught,
        ItemKind::Antidote,
        ItemKind::FirePot,
        ItemKind::BogHerbs,
        ItemKind::SpiderGland,
        ItemKind::GraveMold,
        ItemKind::Plank,
        ItemKind::BurialCloth,
        ItemKind::Salt,
        ItemKind::Wax,
        ItemKind::SmallPot,
        ItemKind::BrightOil,
        ItemKind::SmokePot,
        ItemKind::GhostSalt,
        ItemKind::FlaskOfSpirits,
        ItemKind::WeakVenom,
        ItemKind::StrongVenom,
        ItemKind::SleepDust,
        ItemKind::ProbingPole,
        ItemKind::ChainmailCoat,
        ItemKind::ChainmailCoif,
        ItemKind::ChainmailLegs,
        ItemKind::LeatherCap,
        ItemKind::LeatherCoat,
        ItemKind::LeatherLegs,
        ItemKind::LeatherBoots,
        ItemKind::LinenBoots,
        ItemKind::Sandals,
        ItemKind::LinenTunic,
        ItemKind::Coins,
        ItemKind::Chalice,
        ItemKind::Amphora,
        ItemKind::Gem,
        ItemKind::Plate,
        ItemKind::Necklace,
        ItemKind::Ring,
        ItemKind::GemRing,
        ItemKind::GemNecklace,
        ItemKind::Torc,
        ItemKind::Brooch,
        ItemKind::ArmRing,
        ItemKind::Goblet,
        ItemKind::DrinkingHorn,
        ItemKind::Bowl,
        ItemKind::Figurine,
        ItemKind::BurialMask,
        ItemKind::OrganJar,
        ItemKind::BlackJar,
        ItemKind::SealStone,
        ItemKind::Testament,
        ItemKind::Letter,
        ItemKind::Bag,
        ItemKind::Sack,
        ItemKind::Pack,
        ItemKind::Urn,
        ItemKind::Grapnel,
        ItemKind::BlockAndTackle,
        ItemKind::HandMirror,
        ItemKind::CagedFinch,
        ItemKind::PartedRope,
        ItemKind::ArcaneSpellbook,
        ItemKind::BloodSpellbook,
        ItemKind::NecromancySpellbook,
        ItemKind::SpellScroll,
        ItemKind::WoodenMug,
        ItemKind::BeerSkin,
        ItemKind::BrideBones,
        ItemKind::BurialCup,
        ItemKind::BloodSkin,
        ItemKind::FoulSkin,
        ItemKind::BladePiece,
        ItemKind::DungeonBlade,
        ItemKind::HungryBlade,
        ItemKind::SpeakingBlade,
        ItemKind::WrappedBody,
        ItemKind::GateLetter,
        ItemKind::CastleKey,
        ItemKind::RawMeat,
        ItemKind::RoastMeat,
        ItemKind::DeerHide,
        ItemKind::BoarHide,
        ItemKind::FoxPelt,
        ItemKind::RabbitSkin,
        ItemKind::Woundwort,
        ItemKind::Vervain,
        ItemKind::Monkshood,
        ItemKind::PineResin,
        ItemKind::WoundSalve,
        ItemKind::CalmingDraught,
        ItemKind::Bones,
        ItemKind::Earrings,
        ItemKind::Earring,
        ItemKind::Hairpin,
        ItemKind::Circlet,
        ItemKind::BeltBuckle,
        ItemKind::CloakChain,
        ItemKind::SealRing,
        ItemKind::WideCuff,
        ItemKind::Anklet,
        ItemKind::CollarPlate,
        ItemKind::ScabbardFittings,
        ItemKind::AmberBeads,
        ItemKind::GlassBeads,
        ItemKind::BonePendant,
        ItemKind::BoneComb,
        ItemKind::IvoryComb,
        ItemKind::BronzeMirror,
        ItemKind::PerfumeBottle,
        ItemKind::GraveLamp,
        ItemKind::CandleHolder,
        ItemKind::IncenseBurner,
        ItemKind::HandBell,
        ItemKind::BoneDice,
        ItemKind::GamingPieces,
        ItemKind::GamingSet,
        ItemKind::ToyHorse,
        ItemKind::FamilyPapers,
        ItemKind::GraveCloth,
        ItemKind::SmallGod,
        ItemKind::IvoryBox,
        ItemKind::LiddedJar,
        ItemKind::TitheScales,
        ItemKind::OtterClasp,
        ItemKind::HearthRing,
        ItemKind::LampbearersHelm,
        ItemKind::ReedWhistle,
        ItemKind::SmithKingsNail,
        ItemKind::ReckonersTally,
        ItemKind::QuietHand,
        ItemKind::OldStandfast,
        ItemKind::GravewifesThimble,
        ItemKind::MournersHood,
        ItemKind::CrownOfTheLowDoor,
        ItemKind::Firewood,
        ItemKind::Berries,
        ItemKind::Mushrooms,
        ItemKind::RawFish,
        ItemKind::RoastFish,
        ItemKind::SmokedMeat,
        ItemKind::FishingRod,
        ItemKind::ElkHide,
        ItemKind::WolfPelt,
        ItemKind::BearPelt,
        ItemKind::Feathers,
        ItemKind::Snare,
        ItemKind::Honeycomb,
        ItemKind::WithyTrap,
        ItemKind::FurBlanket,
        ItemKind::Fleece,
        ItemKind::FieldGreens,
        ItemKind::HornBow,
        ItemKind::LongBow,
        ItemKind::Sling,
        ItemKind::HandCrossbow,
        ItemKind::Crossbow,
        ItemKind::HeavyCrossbow,
        ItemKind::ShortSword,
        ItemKind::LongSword,
        ItemKind::Falchion,
        ItemKind::Estoc,
        ItemKind::GreatSword,
        ItemKind::Pike,
        ItemKind::Halberd,
        ItemKind::Javelin,
        ItemKind::WarHammer,
        ItemKind::Flail,
        ItemKind::Quarterstaff,
        ItemKind::Bolts,
        ItemKind::SlingStones,
        ItemKind::Stake,
        ItemKind::WoolTunic,
        ItemKind::PaddedJack,
        ItemKind::HideVest,
        ItemKind::Robe,
        ItemKind::StuddedCoat,
        ItemKind::ScaleCoat,
        ItemKind::MailHauberk,
        ItemKind::Cuirass,
        ItemKind::Breastplate,
        ItemKind::WoolCloak,
        ItemKind::DarkCloak,
        ItemKind::FurCloak,
        ItemKind::Surcoat,
        ItemKind::LeatherBracers,
        ItemKind::Armguards,
        ItemKind::MailMittens,
        ItemKind::Gauntlets,
        ItemKind::WoolTrousers,
        ItemKind::HideKilt,
        ItemKind::Greaves,
        ItemKind::LegPlates,
        ItemKind::FurBoots,
        ItemKind::NailedBoots,
        ItemKind::FeltHat,
        ItemKind::WoolHood,
        ItemKind::WolfHood,
        ItemKind::Skullcap,
        ItemKind::NasalHelm,
        ItemKind::HornedHelm,
        ItemKind::CrestedHelm,
        ItemKind::GreatHelm,
        ItemKind::Vial,
        ItemKind::PotionFlask,
        ItemKind::EmptyVial,
        ItemKind::SmellingSalts,
        ItemKind::Splint,
        ItemKind::Whetstone,
        ItemKind::Caltrops,
        ItemKind::WatchCandle,
        ItemKind::ClatterPot,
        ItemKind::Grease,
        ItemKind::ChalkDust,
    ];

    /// The kind's row in the item file.
    pub fn def(self) -> &'static ItemDef {
        crate::data::data().item(self)
    }
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        &self.def().name
    }

    pub fn category(self) -> ItemCategory {
        self.def().category
    }

    /// Whether it holds the day it was got on, and is thrown out some days
    /// after (`World::forage_turns`).
    pub(crate) fn turns_bad(self) -> bool {
        matches!(
            self,
            Self::Berries
                | Self::Mushrooms
                | Self::FieldGreens
                | Self::RawFish
                | Self::RoastFish
                | Self::RoastMeat
        )
    }

    /// Wood and food got in the open country, which no trader deals in but
    /// those named in data/camp.ron.
    pub(crate) fn off_the_land(self) -> bool {
        matches!(
            self,
            Self::Firewood
                | Self::Stake
                | Self::Berries
                | Self::Mushrooms
                | Self::FieldGreens
                | Self::RawFish
                | Self::RoastFish
                | Self::SmokedMeat
        )
    }

    /// How many, in words: "1 torch", "3 torches", "4 bog herbs", and
    /// "some bog herbs" for one of a kind whose name is already plural.
    pub fn counted(self, n: u32) -> String {
        let name = self.name();
        // "2 pairs of earrings", "3 rings with a gem".
        for part in [" of ", " with "] {
            if let Some((head, rest)) = name.split_once(part) {
                return format!("{n} {head}{}{part}{rest}", if n == 1 { "" } else { "s" });
            }
        }
        if matches!(self, Self::Firewood | Self::SmokedMeat | Self::Honeycomb) {
            let pieces = if n == 1 { "piece" } else { "pieces" };
            return format!("{n} {pieces} of {name}");
        }
        if self == Self::FieldGreens {
            let armfuls = if n == 1 { "armful" } else { "armfuls" };
            return format!("{n} {armfuls} of {name}");
        }
        if matches!(self, Self::Berries | Self::Feathers) {
            let handfuls = if n == 1 { "handful" } else { "handfuls" };
            return format!("{n} {handfuls} of {name}");
        }
        if matches!(self, Self::RawFish | Self::RoastFish) {
            return format!("{n} {name}");
        }
        if matches!(self, Self::RawMeat | Self::RoastMeat) {
            let cuts = if n == 1 { "cut" } else { "cuts" };
            return format!("{n} {cuts} of {name}");
        }
        if name.ends_with('s') {
            return if n == 1 {
                format!("some {name}")
            } else {
                format!("{n} {name}")
            };
        }
        if n == 1 {
            return format!("1 {name}");
        }
        if name.ends_with("ch") || name.ends_with("sh") || name.ends_with('x') {
            format!("{n} {name}es")
        } else {
            format!("{n} {name}s")
        }
    }

    /// What it is called with its metal: "gold torc", "pair of gold
    /// earrings".
    pub fn made_name(self, make: Make) -> String {
        let name = self.name();
        // Where in the name the metal goes, if not in front.
        let after = match self {
            Self::Earrings => "pair of ",
            Self::Earring => "single ",
            Self::WideCuff => "wide ",
            Self::ScabbardFittings => "set of ",
            Self::SmallGod => "small ",
            _ => "",
        };
        let rest = name.strip_prefix(after).unwrap_or(name);
        format!("{after}{} {rest}", make.name())
    }

    /// Size in container cells (width, height).
    pub fn grid_size(self) -> (u32, u32) {
        self.def().size
    }

    /// Equipment slots the item may go into.
    pub fn equip_slots(self) -> &'static [EquipSlot] {
        &self.def().slots
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        self.def().storage
    }

    /// How many come in a fresh bundle; 1 for single things.
    pub fn bundle(self) -> u32 {
        self.def().bundle
    }

    /// How many share one cell. Coins go a hundred to the cell, gems of
    /// a kind ten, arrows a quiver's worth.
    pub fn stack_limit(self) -> u32 {
        self.def().stack
    }

    /// Weight of one, in tenths of a stone.
    pub fn weight(self) -> u32 {
        self.def().weight
    }

    /// Pottery and the like: it breaks when dropped.
    pub fn is_fragile(self) -> bool {
        self.def().fragile
    }

    /// Whether it is made of copper, bronze, silver or gold, and priced
    /// by which.
    pub fn has_make(self) -> bool {
        self.def().makes.is_some()
    }

    /// Price in silver in copper (or clay), bronze, silver and gold.
    fn make_prices(self) -> Option<[u32; 4]> {
        self.def().makes.map(|(a, b, c, d)| [a, b, c, d])
    }

    /// Whether items of this kind are made of a metal and wear down, so
    /// they carry a [`Quality`].
    pub fn has_quality(self) -> bool {
        self.def().wears
    }
}

/// What a metal item is made of.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Material {
    Copper,
    Bronze,
    Iron,
    Steel,
    NordicSteel,
    MagicalAlloy,
}

impl Material {
    pub const ALL: [Material; 6] = [
        Self::Copper,
        Self::Bronze,
        Self::Iron,
        Self::Steel,
        Self::NordicSteel,
        Self::MagicalAlloy,
    ];

    pub fn name(self) -> &'static str {
        &crate::data::data().materials.metals[self as usize].name
    }

    /// What the metal adds, as the metal table has it.
    pub fn modifier(self) -> i32 {
        crate::data::data().materials.metals[self as usize].modifier
    }
}

impl Material {
    /// What the metal does to the iron price, in tenths.
    pub fn price_tenths(self) -> u32 {
        crate::data::data().materials.metals[self as usize].price_x10
    }
}

/// What a grave good is made of.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Make {
    /// Copper, or fired clay for vessels.
    Copper,
    Bronze,
    Silver,
    Gold,
}

impl Make {
    pub const ALL: [Make; 4] = [Self::Copper, Self::Bronze, Self::Silver, Self::Gold];

    pub fn name(self) -> &'static str {
        match self {
            Self::Copper => "copper",
            Self::Bronze => "bronze",
            Self::Silver => "silver",
            Self::Gold => "gold",
        }
    }
}

/// The stones the dead were buried with. The order is the order they were
/// thought of, and saves go by it; [`GemKind::ALL`] has the cheapest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GemKind {
    Amber,
    Jet,
    Garnet,
    Pearl,
    Amethyst,
    Sapphire,
    Ruby,
    Moonstone,
    Opal,
    Emerald,
}

impl GemKind {
    pub const ALL: [GemKind; 10] = [
        Self::Amber,
        Self::Jet,
        Self::Moonstone,
        Self::Garnet,
        Self::Pearl,
        Self::Amethyst,
        Self::Opal,
        Self::Sapphire,
        Self::Emerald,
        Self::Ruby,
    ];

    fn def(self) -> &'static crate::data::GemDef {
        let gems = &crate::data::data().materials.gems;
        gems.iter()
            .find(|g| g.id == self)
            .expect("the data has a row for every stone")
    }

    pub fn name(self) -> &'static str {
        &self.def().name
    }

    /// Worth in silver.
    pub fn price(self) -> u32 {
        self.def().price
    }
}

/// How worn an item is.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Condition {
    Rusted,
    Damaged,
    Average,
    Good,
    Pristine,
}

impl Condition {
    pub const ALL: [Condition; 5] = [
        Self::Rusted,
        Self::Damaged,
        Self::Average,
        Self::Good,
        Self::Pristine,
    ];

    pub fn name(self) -> &'static str {
        &crate::data::data().materials.conditions[self as usize].name
    }

    pub fn modifier(self) -> i32 {
        crate::data::data().materials.conditions[self as usize].modifier
    }

    /// What wear does to the price, in quarters.
    pub fn price_quarters(self) -> u32 {
        crate::data::data().materials.conditions[self as usize].price_x4
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Quality {
    pub material: Material,
    pub condition: Condition,
}

impl Quality {
    pub const PLAIN: Quality = Quality {
        material: Material::Iron,
        condition: Condition::Average,
    };

    /// Combined bonus or penalty from metal and wear, never better than
    /// +4 or worse than -3.
    pub fn modifier(self) -> i32 {
        (self.material.modifier() + self.condition.modifier()).clamp(-3, 4)
    }

    /// What quality adds to the damage a piece of armour stops: half.
    pub fn armour_modifier(self) -> i32 {
        self.modifier() / 2
    }
}

/// Where an item currently is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemLocation {
    Ground(GridPos),
    Container(ContainerId),
    Equipped(EquipSlot),
    /// Used up or destroyed: a torch burnt to the stub, oil poured out.
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub kind: ItemKind,
    pub location: ItemLocation,
    /// Storage carried by this item (bags).
    pub container: Option<ContainerId>,
    /// Metal and wear, for kinds that have them.
    pub quality: Option<Quality>,
    /// Burning right now (light sources only).
    pub lit: bool,
    /// Remaining light or drinks. For sealed items this stores the
    /// contents tag (amphora) or the fixed spell index (spell scroll).
    /// Jewelry and the art of the graves keep how well they are made here,
    /// and the seed of how they look (`craft.rs`).
    pub fuel: u32,
    /// How many there are, for things carried in bundles.
    pub count: u32,
    /// Copper, bronze, silver or gold, for grave goods and coins.
    pub make: Option<Make>,
    /// The stone, for gems and for pieces set with one.
    pub gem: Option<GemKind>,
    /// Known for what it is. A gem is a "stone" until someone names it.
    pub identified: bool,
    /// The looter has had their one look at it with Lore.
    pub studied: bool,
    /// A piece with a history: worth three times its like.
    pub notable: bool,
    /// The lock a key turns.
    pub opens: Option<StructureId>,
    /// Turned on its side in the grid.
    pub rotated: bool,
    /// The rite written on it (scrolls).
    pub rite: Option<crate::rite::RiteId>,
    /// Filled with bright oil (lamps): it lights further. A box that is
    /// open, or a toy that has been laid back once (`oddments.rs`).
    pub bright: bool,
    /// A testament whose seal is broken, or papers: read, and worth half.
    /// A box forced open.
    pub read: bool,
    /// A named piece of a hand-made tomb, by its id in
    /// `data/text/tombs.ron`.
    pub piece: Option<String>,
    /// The sorceress's errand this was taken for, by its number: a black
    /// jar lifted whole, a piece a barrow lord let fall.
    pub errand: Option<u8>,
}

impl Item {
    /// One of a kind, nowhere yet: plain iron where that applies,
    /// bronze where it is a grave good.
    pub fn blank(kind: ItemKind) -> Self {
        Self {
            kind,
            location: ItemLocation::Gone,
            container: None,
            quality: kind.has_quality().then(|| kind.cast(Quality::PLAIN)),
            lit: false,
            fuel: match kind {
                ItemKind::Waterskin | ItemKind::BeerSkin => crate::provisions::rules().skin_drinks,
                ItemKind::WoodenMug | ItemKind::BurialCup | ItemKind::BloodSkin => 1,
                ItemKind::Whetstone => crate::potions::rules().goods.whet_uses,
                _ => kind.burn_turns(),
            },
            count: kind.bundle(),
            make: kind.has_make().then_some(Make::Bronze),
            gem: None,
            identified: true,
            studied: false,
            notable: false,
            opens: None,
            rotated: false,
            rite: None,
            bright: false,
            read: false,
            piece: None,
            errand: None,
        }
    }

    /// Name as shown to the player, with "storied" before a piece of
    /// note.
    pub fn display_name(&self) -> String {
        if let Some(name) = self
            .piece
            .as_deref()
            .and_then(crate::tomb::piece_text)
            .map(|p| p.name.clone())
        {
            name
        } else if let Some(rite) = self.rite {
            format!(
                "scroll of {}",
                crate::ritual::Ritual::from_legacy(rite).name()
            )
        } else if self.read && self.kind == ItemKind::Testament {
            "testament, read".to_string()
        } else if self.notable {
            format!("storied {}", self.plain_name())
        } else if let Some(work) = self.craft_name() {
            format!("{work} {}", self.plain_name())
        } else {
            self.plain_name()
        }
    }

    /// Name as shown to the player, e.g. "rusted bronze sword", "gold
    /// chalice", "silver pieces (40)".
    pub(crate) fn plain_name(&self) -> String {
        if let Some((name, _)) = self.body_words() {
            return name.clone();
        }
        if self.eternal() {
            return self.eternal_name();
        }
        if let Some(name) = self.dead_name() {
            return name;
        }
        if let Some(name) = self
            .poured_name()
            .or_else(|| self.piece_name())
            .or_else(|| self.vessel_name())
        {
            return name;
        }
        if self.is_scattered() {
            return crate::potions::scattered_name();
        }
        let kind = self.kind;
        let counted = |name: String| {
            if self.count > 1 || kind.bundle() > 1 {
                format!("{name} ({})", self.count)
            } else {
                name
            }
        };
        match kind {
            ItemKind::Amphora => {
                if let Some(liquid) = crate::liquids::Liquid::in_amphora(self) {
                    return liquid.amphora_name();
                }
            }
            ItemKind::SpellScroll => {
                if let Some(spell) = self.scroll_spell() {
                    return format!("{} ({})", kind.name(), spell.name());
                }
            }
            ItemKind::WoodenMug | ItemKind::BeerSkin => return self.beer_name(),
            _ if self.is_loaded() => return format!("loaded {}", kind.name()),
            ItemKind::Waterskin => {
                return match self.fuel {
                    0 => "waterskin, empty".to_string(),
                    1 => "waterskin (a day's water)".to_string(),
                    n => format!("waterskin ({n} days' water)"),
                }
            }
            ItemKind::Coins => {
                return counted(
                    match self.make {
                        Some(Make::Gold) => "gold crowns",
                        Some(Make::Silver) => "silver pieces",
                        _ => "copper bits",
                    }
                    .to_string(),
                )
            }
            ItemKind::Gem => {
                return counted(match self.gem.filter(|_| self.identified) {
                    Some(gem) => gem.name().to_string(),
                    None => "uncut stone".to_string(),
                })
            }
            ItemKind::GemRing | ItemKind::GemNecklace => {
                let piece = if kind == ItemKind::GemRing {
                    "ring"
                } else {
                    "necklace"
                };
                let metal = self
                    .make
                    .map_or(String::new(), |m| format!("{} ", m.name()));
                return match self.gem.filter(|_| self.identified) {
                    Some(gem) => format!("{metal}{piece} set with {}", gem.name()),
                    None => format!("{metal}{piece} set with a stone"),
                };
            }
            _ => {}
        }
        if let Some(make) = self.make {
            // Pottery is clay where metal would be copper.
            let stuff = match (make, kind) {
                (Make::Copper, ItemKind::Bowl | ItemKind::Figurine) => "clay",
                (make, _) => make.name(),
            };
            return match stuff {
                "clay" => format!("clay {}", kind.name()),
                _ => kind.made_name(make),
            };
        }
        match kind {
            ItemKind::FamilyPapers if self.read => return format!("{}, read", kind.name()),
            ItemKind::IvoryBox if self.read => return format!("{}, broken open", kind.name()),
            ItemKind::IvoryBox if self.bright => return format!("{}, open", kind.name()),
            _ => {}
        }
        counted(match self.quality {
            Some(q) if q.condition == Condition::Average => {
                format!("{} {}", q.material.name(), kind.name())
            }
            Some(q) => format!(
                "{} {} {}",
                q.condition.name(),
                q.material.name(),
                kind.name()
            ),
            None => match self.dye() {
                Some(dye) => format!("{} {}", dye.name(), kind.name()),
                None => kind.name().to_string(),
            },
        })
    }

    /// Weight in tenths of a stone, not counting what is inside it.
    /// Coins weigh a stone a hundred.
    pub fn weight(&self) -> u32 {
        match self.kind {
            ItemKind::Coins => self.count.div_ceil(10),
            ItemKind::Arrows | ItemKind::Bolts | ItemKind::SlingStones | ItemKind::Spikes => {
                self.kind.weight()
            }
            kind => kind.weight() * self.count.max(1),
        }
    }

    /// What it is worth, in tenths of a silver piece: the price in the
    /// tables, by metal and wear for gear and by make for grave goods. A
    /// stone nobody has named is valued as the cheapest it could be.
    pub fn value(&self) -> u32 {
        let kind = self.kind;
        let each = match kind {
            ItemKind::Coins => {
                crate::data::data().materials.coins[self.make.unwrap_or(Make::Copper) as usize].1
            }
            ItemKind::Gem => 10 * self.gem_price(),
            _ => {
                let base = match (kind.make_prices(), self.make) {
                    (Some(prices), make) => prices[make.unwrap_or(Make::Copper) as usize],
                    (None, _) => kind.def().price,
                };
                let gem = if matches!(kind, ItemKind::GemRing | ItemKind::GemNecklace) {
                    self.gem_price()
                } else {
                    0
                };
                let base = self.vessel_price().unwrap_or(base);
                let tenths = match self.quality {
                    // Iron price, times the metal, times the wear, never
                    // under one silver.
                    Some(q) => (base * q.material.price_tenths() * q.condition.price_quarters()
                        / 4)
                    .max(10),
                    None => base * 10,
                };
                tenths * self.craft_price_x10() / 10 + gem * 10
            }
        };
        let all = match kind {
            ItemKind::Arrows | ItemKind::Bolts | ItemKind::SlingStones | ItemKind::Spikes => {
                each * self.count / kind.bundle().max(1)
            }
            _ => each * self.count.max(1),
        };
        // A testament that has been read has told what it had to tell.
        let all = if self.read { all / 2 } else { all } + self.eternal_value();
        if self.notable {
            all * 3
        } else {
            all
        }
    }

    fn gem_price(&self) -> u32 {
        match self.gem {
            Some(gem) if self.identified => gem.price(),
            _ => GemKind::Amber.price(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_from_the_sheet() {
        assert_eq!(ItemKind::Sword.grid_size(), (1, 3));
        assert_eq!(ItemKind::Shovel.grid_size(), (1, 4));
        assert_eq!(ItemKind::ChainmailCoat.grid_size(), (2, 3));
        assert_eq!(ItemKind::Amphora.grid_size(), (1, 3));
        // Everything fits in a bag.
        for kind in ItemKind::ALL {
            let (w, h) = kind.grid_size();
            assert!(w <= 6 && h <= 5, "{kind:?}");
        }
    }

    #[test]
    fn quality_modifiers() {
        assert_eq!(Condition::Pristine.modifier(), 2);
        assert_eq!(Condition::Rusted.modifier(), -2);
        let q = Quality {
            material: Material::NordicSteel,
            condition: Condition::Damaged,
        };
        assert_eq!(q.modifier(), 1);
        assert!(ItemKind::Sword.has_quality());
        assert!(!ItemKind::Gem.has_quality());
    }

    fn item(kind: ItemKind) -> Item {
        Item {
            make: None,
            ..Item::blank(kind)
        }
    }

    #[test]
    fn prices_follow_the_formula() {
        // The worked examples of the price table.
        let sword = |material, condition| Item {
            quality: Some(Quality {
                material,
                condition,
            }),
            ..item(ItemKind::Sword)
        };
        assert_eq!(sword(Material::Bronze, Condition::Damaged).value(), 320);
        assert_eq!(sword(Material::Iron, Condition::Average).value(), 800);
        assert_eq!(sword(Material::Steel, Condition::Good).value(), 3600);
        let coat = Item {
            quality: Some(Quality {
                material: Material::Iron,
                condition: Condition::Rusted,
            }),
            ..item(ItemKind::ChainmailCoat)
        };
        assert_eq!(coat.value(), 1000);
        // Grave goods by what they are made of.
        let chalice = |make| Item {
            make: Some(make),
            ..item(ItemKind::Chalice)
        };
        assert_eq!(chalice(Make::Bronze).value(), 100);
        assert_eq!(chalice(Make::Gold).value(), 1500);
        assert_eq!(chalice(Make::Gold).display_name(), "gold chalice");
        // Coins are money, and a hundred weigh a stone.
        let crowns = Item {
            make: Some(Make::Gold),
            count: 100,
            ..item(ItemKind::Coins)
        };
        assert_eq!((crowns.value(), crowns.weight()), (10_000, 10));
        assert_eq!(crowns.display_name(), "gold crowns (100)");
        // A stone is worth little until it has a name.
        let mut ruby = Item {
            gem: Some(GemKind::Ruby),
            identified: false,
            ..item(ItemKind::Gem)
        };
        assert_eq!(
            (ruby.display_name().as_str(), ruby.value()),
            ("uncut stone", 200)
        );
        ruby.identified = true;
        assert_eq!((ruby.display_name().as_str(), ruby.value()), ("ruby", 3000));
    }

    #[test]
    fn every_kind_is_a_row_with_a_weight_and_a_price() {
        for kind in ItemKind::ALL {
            let def = kind.def();
            assert!(!def.name.is_empty());
            assert!(def.weight <= 160, "{kind:?}");
            assert_eq!(def.price == 0, kind.is_artifact(), "{kind:?}");
        }
        assert_eq!(ItemKind::ChainmailCoat.weight(), 120);
        assert!(ItemKind::Urn.is_fragile() && !ItemKind::Sword.is_fragile());
    }
}
