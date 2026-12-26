//! Brewing, distilling and crafting. Three skills turn what the barrows
//! hold into supplies: Witchcraft brews, Poisons distils, Crafting
//! builds. The recipes are rows of `data/recipes.ron`; this gathers what
//! goes into them, makes a batch at camp or beside a flame in the field,
//! and sees to what the simpler products do when used.

use std::path::Path;
use std::sync::{LazyLock, OnceLock};

use serde::Deserialize;

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::combat::Family;
use crate::entity::{Item, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::loot::Find;
use crate::noise::Sound;
use crate::potions::Potion;
use crate::rules::Skill;
use crate::task::{Job, Task};
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::{Hurt, Location, Severity};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BeerWords {
    mug: String,
    empty_mug: String,
    last: String,
    skin: String,
    drink_mug: String,
    drink_skin: String,
    empty: String,
    note: String,
    drank_mug: String,
    drank_skin: String,
    drained: String,
    drink_water: String,
    water_note: String,
    drank_water: String,
}

static BEER: LazyLock<BeerWords> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/beer.ron")).expect("data/text/beer.ron")
});

impl Item {
    pub(crate) fn beer_name(&self) -> String {
        match (self.kind, self.fuel) {
            (ItemKind::WoodenMug, 0) => BEER.empty_mug.clone(),
            (ItemKind::WoodenMug, _) => BEER.mug.clone(),
            (ItemKind::BeerSkin, 1) => BEER.last.clone(),
            (ItemKind::BeerSkin, n) => BEER.skin.replace("{left}", &n.to_string()),
            _ => unreachable!("only mugs and beer skins carry beer"),
        }
    }
}

/// A recipe, by its row in `data/recipes.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RecipeId {
    HealingDraught,
    Antidote,
    BrightOil,
    FirePot,
    SmokePot,
    GhostSalt,
    WeakVenom,
    StrongVenom,
    SleepDust,
    Torches,
    Bandages,
    TunicBandages,
    AlarmLine,
    ProbingPole,
    RoastMeat,
    WoundSalve,
    CalmingDraught,
    RootVenom,
    ResinTorches,
    RoastFish,
    FishingRod,
    Snares,
    Fletching,
    FurBlanket,
    PeltBlanket,
    FleeceBlanket,
    CrossbowStock,
    Bolts,
    HideVest,
    HideKilt,
    WolfHood,
    WolfCloak,
    BearCloak,
    FurBoots,
    Splints,
    WatchCandles,
    ClatterPot,
    Grease,
    ChalkDust,
    SmellingSalts,
    Mending,
    Vigour,
    OxStrength,
    Quickness,
    StoneSkin,
    OwlSight,
    StillHeart,
    Courage,
    Thistledown,
    FireWard,
    ClearBreath,
    Purging,
    Finding,
    HallowedWater,
    Venom,
    Slumber,
    BottledFire,
}

impl RecipeId {
    pub const ALL: [RecipeId; 57] = [
        Self::HealingDraught,
        Self::Antidote,
        Self::BrightOil,
        Self::FirePot,
        Self::SmokePot,
        Self::GhostSalt,
        Self::WeakVenom,
        Self::StrongVenom,
        Self::SleepDust,
        Self::Torches,
        Self::Bandages,
        Self::TunicBandages,
        Self::AlarmLine,
        Self::ProbingPole,
        Self::RoastMeat,
        Self::WoundSalve,
        Self::CalmingDraught,
        Self::RootVenom,
        Self::ResinTorches,
        Self::RoastFish,
        Self::FishingRod,
        Self::Snares,
        Self::Fletching,
        Self::FurBlanket,
        Self::PeltBlanket,
        Self::FleeceBlanket,
        Self::CrossbowStock,
        Self::Bolts,
        Self::HideVest,
        Self::HideKilt,
        Self::WolfHood,
        Self::WolfCloak,
        Self::BearCloak,
        Self::FurBoots,
        Self::Splints,
        Self::WatchCandles,
        Self::ClatterPot,
        Self::Grease,
        Self::ChalkDust,
        Self::SmellingSalts,
        Self::Mending,
        Self::Vigour,
        Self::OxStrength,
        Self::Quickness,
        Self::StoneSkin,
        Self::OwlSight,
        Self::StillHeart,
        Self::Courage,
        Self::Thistledown,
        Self::FireWard,
        Self::ClearBreath,
        Self::Purging,
        Self::Finding,
        Self::HallowedWater,
        Self::Venom,
        Self::Slumber,
        Self::BottledFire,
    ];

    pub fn def(self) -> &'static RecipeDef {
        recipes()
            .recipes
            .iter()
            .find(|r| r.id == self)
            .expect("every recipe has its row")
    }

    /// The name as the smoke scripts and the save know it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|r| format!("{r:?}").eq_ignore_ascii_case(id))
    }
}

/// What a pair of ones brings on top of the waste.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Fumble {
    Nothing,
    /// Weak poison: the maker tasted it, or breathed over it.
    Sick,
    /// Strong poison.
    Poisoned,
    /// Hot oil over the hands.
    Scalded,
    /// The pot goes up.
    Burnt,
    /// Grave mold in the air.
    Spores,
    /// What was kept in the jar gets out.
    Loosed,
    /// The dust takes its maker.
    Asleep,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeDef {
    pub id: RecipeId,
    pub name: String,
    pub skill: Skill,
    pub difficulty: Difficulty,
    pub needs: Vec<(ItemKind, u32)>,
    /// Also takes one small piece of metal.
    #[serde(default)]
    pub trinket: bool,
    pub makes: (ItemKind, u32),
    /// What is in the vial that comes out. Only whoever knows it can make
    /// it.
    #[serde(default)]
    pub potion: Option<Potion>,
    /// Wants a flame beside the work when away from camp.
    pub fire: bool,
    /// Turns a batch takes away from camp.
    pub turns: u32,
    pub fumble: Fumble,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrewData {
    pub camp_turns: u32,
    pub herb_turns: u32,
    pub gland_turns: u32,
    pub mold_turns: u32,
    pub cloth_turns: u32,
    pub cloth_dread: i32,
    pub spirits_dread: i32,
    pub spirits_turns: u32,
    pub bright_radius: i32,
    pub scald: i32,
    pub asleep_turns: u32,
    /// How far a pot or a handful of salt is thrown, and dust.
    pub throw_reach: u32,
    pub dust_reach: u32,
    pub fire_turns: u64,
    pub fire_damage: i32,
    pub fire_light: i32,
    pub smoke_turns: u64,
    pub dust_turns: u64,
    pub salt_turns: u64,
    pub salt_damage: i32,
    /// Wounding blows a vial of venom lasts for, and the hits it adds.
    pub venom_doses: u8,
    pub weak_venom_hits: u32,
    pub strong_venom_hits: u32,
    pub line_loudness: i32,
    pub pole_bonus: i32,
    pub recipes: Vec<RecipeDef>,
}

impl BrewData {
    pub fn parse(text: &str) -> Result<BrewData, String> {
        let data: BrewData = ron::from_str(text).map_err(|e| {
            format!(
                "data/recipes.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        for id in RecipeId::ALL {
            if data.recipes.iter().filter(|r| r.id == id).count() != 1 {
                return Err(format!("data/recipes.ron: {id:?} wants exactly one row"));
            }
        }
        for recipe in &data.recipes {
            if recipe.needs.is_empty() || recipe.needs.iter().any(|(_, n)| *n == 0) {
                return Err(format!(
                    "data/recipes.ron: {} is made of nothing",
                    recipe.name
                ));
            }
            if recipe.makes.1 == 0 || recipe.turns == 0 {
                return Err(format!(
                    "data/recipes.ron: {} makes nothing, or takes no time",
                    recipe.name
                ));
            }
        }
        if data.camp_turns == 0 {
            return Err("data/recipes.ron: an evening at camp takes some time".into());
        }
        Ok(data)
    }
}

static RECIPES: OnceLock<BrewData> = OnceLock::new();

/// The recipes, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn recipes() -> &'static BrewData {
    RECIPES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/recipes.ron");
        let built_in = include_str!("../../../data/recipes.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(text) => BrewData::parse(&text),
                Err(e) => Err(format!("data/recipes.ron: {e}")),
            }
        } else {
            BrewData::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// What can be gathered from what is in reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Gather {
    /// Herbs from the edge of the bog.
    Herbs,
    /// The venom gland of a dead crypt spider.
    Gland,
    /// A scraping of grave mold, taken without bursting the patch.
    Mold,
    /// Linen from the wrappings of the dead.
    Cloth,
}

impl Gather {
    pub const ALL: [Gather; 4] = [Self::Herbs, Self::Gland, Self::Mold, Self::Cloth];

    pub fn label(self) -> &'static str {
        match self {
            Self::Herbs => "Pick herbs at the edge of the bog",
            Self::Gland => "Cut the gland out of the dead spider",
            Self::Mold => "Scrape a sample of the grave mold",
            Self::Cloth => "Take linen from the wrappings of the dead",
        }
    }
}

/// A batch on the go away from camp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Batch {
    pub recipe: RecipeId,
    pub at: GridPos,
    pub done: u32,
    pub total: u32,
}

/// What gathering has used up, and what is half made.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Brewing {
    /// Bog tiles picked clean.
    pub picked: Vec<(i32, i32)>,
    /// Dead spiders whose gland is out.
    pub milked: Vec<ActorId>,
    /// Mold patches a sample has been taken from.
    pub sampled: Vec<GridPos>,
    /// Burials whose linen is gone.
    pub stripped: Vec<StructureId>,
    pub batch: Option<Batch>,
    /// The turn the drink wears off; 0 for sober.
    pub tipsy_until: u64,
    /// The day a flask of spirits last did any good.
    pub drank_day: Option<u64>,
    /// Where a fire pot burns: the middle of three tiles by three.
    pub fires: Vec<Patch>,
    /// Where a smoke pot hangs, the same size.
    pub smokes: Vec<Patch>,
    /// Lines of ghost salt on the floor.
    pub salt: Vec<Patch>,
    /// Alarm lines set across the floor.
    pub lines: Vec<GridPos>,
    /// What is on the blade.
    pub venom: Option<Venom>,
    /// No whisperer comes near before this turn.
    pub salted_until: u64,
}

/// Something laid or burning on the floor until a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Patch {
    pub pos: GridPos,
    pub until: u64,
}

impl Patch {
    /// Whether a cell is one of the nine it covers.
    pub(crate) fn covers(&self, pos: GridPos) -> bool {
        self.pos.level == pos.level
            && (self.pos.x - pos.x).abs() <= 1
            && (self.pos.y - pos.y).abs() <= 1
    }
}

/// Venom on a weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Venom {
    pub item: ItemId,
    pub strong: bool,
    pub doses: u8,
}

/// A line of the making screen.
#[derive(Debug, Clone, PartialEq)]
pub struct MakeRow {
    pub label: String,
    pub price: String,
    pub note: String,
    pub live: bool,
    pub act: Action,
}

/// The small metal an alarm line's clapper is made of.
const TRINKETS: [ItemKind; 6] = [
    ItemKind::Ring,
    ItemKind::Earring,
    ItemKind::Brooch,
    ItemKind::BeltBuckle,
    ItemKind::ArmRing,
    ItemKind::HandBell,
];

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

fn turns_text(turns: u32) -> String {
    if turns == 1 {
        "1 turn".to_string()
    } else {
        format!("{turns} turns")
    }
}

impl World {
    pub fn brewing(&self) -> &Brewing {
        &self.brew
    }

    /// How many of a kind the looter carries, counting what is stacked.
    pub fn carried_count(&self, kind: ItemKind) -> u32 {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .map(|i| self.item(i).count.max(1))
            .sum()
    }

    /// How many of a kind the looter carries that are not worn or in hand.
    fn loose_count(&self, kind: ItemKind) -> u32 {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .filter(|i| !matches!(self.item(*i).location, ItemLocation::Equipped(_)))
            .map(|i| self.item(i).count.max(1))
            .sum()
    }

    /// Uses up one of a thing: one off the stack, or the thing itself.
    pub(crate) fn use_up(&mut self, id: ItemId) {
        let item = &mut self.items[id.0 as usize];
        if item.count > 1 {
            item.count -= 1;
        } else {
            self.destroy_item(id);
        }
    }

    /// Uses up so many of a kind, from the pack before what is worn.
    pub(crate) fn spend(&mut self, kind: ItemKind, mut n: u32) {
        let mut have: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .collect();
        have.sort_by_key(|i| matches!(self.item(*i).location, ItemLocation::Equipped(_)));
        for id in have {
            while n > 0 && self.item(id).location != ItemLocation::Gone {
                self.use_up(id);
                n -= 1;
            }
        }
    }

    /// The cheapest small piece of metal carried.
    fn trinket(&self) -> Option<ItemId> {
        self.carried_items()
            .into_iter()
            .filter(|i| TRINKETS.contains(&self.item(*i).kind))
            .filter(|i| !matches!(self.item(*i).location, ItemLocation::Equipped(_)))
            .min_by_key(|i| self.true_value(*i))
    }

    // ---- gathering -----------------------------------------------------

    fn bog_in_reach(&self) -> Option<(i32, i32)> {
        let here = self.player().pos;
        if !self.is_open_sky(here.level) {
            return None;
        }
        let level = &self.levels[here.level];
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (here.x + dx, here.y + dy)))
            .find(|(x, y)| {
                matches!(level.tile(*x, *y), Tile::Bog { .. })
                    && !self.brew.picked.contains(&(*x, *y))
            })
    }

    fn spider_in_reach(&self) -> Option<ActorId> {
        let here = self.player().pos;
        self.actors()
            .find(|(id, a)| {
                a.kind == ActorKind::CryptSpider
                    && !a.alive
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= 1
                    && !self.brew.milked.contains(id)
            })
            .map(|(id, _)| id)
    }

    fn mold_in_reach(&self) -> Option<GridPos> {
        let here = self.player().pos;
        self.molds.iter().copied().find(|m| {
            m.level == here.level && m.distance(here) <= 1 && !self.brew.sampled.contains(m)
        })
    }

    fn wrappings_in_reach(&self) -> Option<StructureId> {
        let here = self.player().pos;
        self.structures
            .iter()
            .enumerate()
            .map(|(n, st)| (StructureId(n as u32), st))
            .find(|(id, st)| {
                st.pos.level == here.level
                    && st.pos.distance(here) <= 1
                    && !st.hidden
                    && !self.is_false_grave(*id)
                    && match st.kind {
                        StructureKind::Sarcophagus
                        | StructureKind::Coffin
                        | StructureKind::PitGrave => st.state == OpenState::Open,
                        StructureKind::Remains | StructureKind::DeadLooter => true,
                        _ => false,
                    }
                    && !self.brew.stripped.contains(id)
            })
            .map(|(id, _)| id)
    }

    /// What there is to gather within arm's reach.
    pub fn gatherable(&self) -> Vec<Gather> {
        Gather::ALL
            .into_iter()
            .filter(|g| match g {
                Gather::Herbs => self.bog_in_reach().is_some(),
                Gather::Gland => self.spider_in_reach().is_some(),
                Gather::Mold => self.mold_in_reach().is_some(),
                Gather::Cloth => self.wrappings_in_reach().is_some(),
            })
            .collect()
    }

    pub(crate) fn gather_check(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        self.gather_check_with(skill, difficulty, None, events)
    }

    /// The same for a climb: nailed soles help.
    pub(crate) fn climb_check(
        &mut self,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        self.gather_check_with(Skill::Dodge, difficulty, self.nailed_soles(), events)
    }

    fn gather_check_with(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        more: Option<Modifier>,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        modifiers.extend(more);
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check(&mut self.play_rng, &character, skill, difficulty, modifiers);
        events.push(Event::Check(result.clone()));
        result
    }

    /// Gathers one kind of ingredient from what is in reach.
    pub(crate) fn gather(&mut self, what: Gather, events: &mut Vec<Event>) -> u32 {
        let d = recipes();
        if let Some(near) = self.hunter_in_view() {
            say(
                events,
                format!("Not with the {} coming for you.", self.actor_name(near)),
            );
            return cost::FREE;
        }
        match what {
            Gather::Herbs => {
                let Some(tile) = self.bog_in_reach() else {
                    say(
                        events,
                        "There is no bog in reach that has not been picked over.",
                    );
                    return cost::FREE;
                };
                self.brew.picked.push(tile);
                let found = self
                    .gather_check(Skill::Lore, Difficulty::Easy, events)
                    .success;
                if found {
                    self.hand(Find::plain(ItemKind::BogHerbs), events);
                    say(
                        events,
                        "Among the sedge at the water's edge you find the grey-leaved herb the witch pays for, and take what there is.",
                    );
                } else {
                    say(
                        events,
                        "You pull up a good deal of sedge and nothing you could name. This stretch is trampled now.",
                    );
                }
                d.herb_turns * 100
            }
            Gather::Gland => {
                let Some(spider) = self.spider_in_reach() else {
                    say(
                        events,
                        "There is no dead spider in reach with its gland still in it.",
                    );
                    return cost::FREE;
                };
                self.brew.milked.push(spider);
                let result = self.gather_check(Skill::Poisons, Difficulty::Standard, events);
                if result.success {
                    self.hand(Find::plain(ItemKind::SpiderGland), events);
                    say(
                        events,
                        "You open the spider behind the jaws and lift the gland out whole, the size of a plum and still full.",
                    );
                } else {
                    say(
                        events,
                        "The gland splits under the knife and runs out over the floor. There is nothing left worth carrying.",
                    );
                    if result.fumble {
                        say(
                            events,
                            "Some of it is on your hand, and your hand has a cut on it.",
                        );
                        self.poison(false, events);
                    }
                }
                d.gland_turns * 100
            }
            Gather::Mold => {
                let Some(at) = self.mold_in_reach() else {
                    say(events, "There is no grave mold in reach.");
                    return cost::FREE;
                };
                let held = self
                    .gather_check(Skill::Poisons, Difficulty::Hard, events)
                    .success;
                if held {
                    self.brew.sampled.push(at);
                    self.hand(Find::plain(ItemKind::GraveMold), events);
                    say(
                        events,
                        "Breath held, you lift a curl of the patch away on the flat of the knife and fold it into a scrap of cloth. The rest lies as it was.",
                    );
                } else {
                    self.molds.retain(|m| *m != at);
                    self.burst_mold(at, events);
                }
                d.mold_turns * 100
            }
            Gather::Cloth => {
                let Some(burial) = self.wrappings_in_reach() else {
                    say(
                        events,
                        "There are no wrappings in reach that would come away whole.",
                    );
                    return cost::FREE;
                };
                self.brew.stripped.push(burial);
                self.hand(Find::plain(ItemKind::BurialCloth), events);
                say(
                    events,
                    "You unwind a length of linen from what is left of them. It comes away in one piece, and what was under it is not something to look at for long.",
                );
                self.add_dread(d.cloth_dread, events);
                d.cloth_turns * 100
            }
        }
    }

    /// Planks from a coffin or chest that has just been broken open.
    pub(crate) fn wood_from(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let place = if self.levels[at.level]
            .cell(at.x, at.y)
            .is_some_and(|_| self.levels[at.level].tile(at.x, at.y).is_walkable())
        {
            at
        } else {
            here
        };
        if self
            .spawn_item(ItemKind::Plank, ItemLocation::Ground(place))
            .is_some()
        {
            say(events, "A sound plank of it is left among the splinters.");
        }
    }

    // ---- making ----------------------------------------------------------

    /// Whether a flame burns beside the looter.
    pub(crate) fn flame_beside(&self) -> bool {
        self.carried_light().is_some() || self.camp_fire_beside()
    }

    /// What a recipe still wants before a batch can be started, if
    /// anything.
    pub fn recipe_wants(&self, id: RecipeId) -> Option<String> {
        let def = id.def();
        let mut short: Vec<String> = def
            .needs
            .iter()
            .filter(|(kind, n)| self.carried_count(*kind) < *n)
            .map(|(kind, n)| kind.counted(*n))
            .collect();
        if def.trinket && self.trinket().is_none() {
            short.push("a ring, brooch or arm ring in the pack".to_string());
        }
        if !short.is_empty() {
            return Some(format!("You are short of {}.", short.join(", ")));
        }
        if def.potion.is_some_and(|p| !self.knows_potion(p)) {
            return Some("You do not know what it would have to taste of.".to_string());
        }
        if !self.at_camp() && def.fire && !self.flame_beside() {
            return Some("Away from camp it wants a flame burning beside the work.".to_string());
        }
        None
    }

    fn resumable(&self, id: RecipeId) -> Option<Batch> {
        self.brew
            .batch
            .filter(|b| b.recipe == id && b.at == self.player().pos)
    }

    /// Starts a batch, or takes up the one left half made on this spot.
    pub(crate) fn start_making(&mut self, id: RecipeId, events: &mut Vec<Event>) -> u32 {
        let def = id.def();
        if let Some(near) = self.hunter_in_view() {
            say(
                events,
                format!("Not with the {} coming for you.", self.actor_name(near)),
            );
            return cost::FREE;
        }
        if self.player().health.is_down() {
            say(events, "You are in no state for it.");
            return cost::FREE;
        }
        if self.resumable(id).is_some() {
            if def.fire && !self.flame_beside() {
                say(events, "It wants a flame burning beside the work.");
                return cost::FREE;
            }
            say(events, format!("You bend to the {} again.", def.name));
            return self.set_to_making(events);
        }
        if let Some(wants) = self.recipe_wants(id) {
            say(events, wants);
            return cost::FREE;
        }
        if let Some(old) = self.brew.batch.take() {
            say(
                events,
                format!(
                    "The {} you left half made is past saving.",
                    old.recipe.def().name
                ),
            );
        }
        for (kind, n) in &def.needs {
            self.spend(*kind, *n);
        }
        if def.trinket {
            if let Some(piece) = self.trinket() {
                self.destroy_item(piece);
            }
        }
        if self.at_camp() {
            say(
                events,
                format!(
                    "You take a place by the fire and give the evening to {}.",
                    def.name
                ),
            );
            self.skip(recipes().camp_turns as u64, events);
            self.finish_batch(id, events);
            return cost::WAIT;
        }
        self.brew.batch = Some(Batch {
            recipe: id,
            at: self.player().pos,
            done: 0,
            total: def.turns,
        });
        say(
            events,
            format!(
                "You lay out what you need and set to making {}: {}.",
                def.name,
                turns_text(def.turns)
            ),
        );
        self.set_to_making(events)
    }

    fn set_to_making(&mut self, events: &mut Vec<Event>) -> u32 {
        self.task = Some(Task {
            job: Job::Make,
            target: None,
            tool: None,
            loudness: 0,
            sound: Sound::Step,
            stamina: 0,
        });
        self.continue_task(events)
    }

    /// One more turn over the batch.
    pub(crate) fn make_turn(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(batch) = self.brew.batch else {
            self.task = None;
            return cost::FREE;
        };
        let def = batch.recipe.def();
        if batch.at != self.player().pos {
            self.task = None;
            say(events, "You have left the work.");
            return cost::FREE;
        }
        if def.fire && !self.flame_beside() {
            self.task = None;
            say(
                events,
                "Your flame is out, and the work stops with it. It will keep for a while if you get another lit.",
            );
            return cost::FREE;
        }
        let done = batch.done + 1;
        if done >= batch.total {
            self.task = None;
            self.brew.batch = None;
            self.finish_batch(batch.recipe, events);
        } else if let Some(b) = &mut self.brew.batch {
            b.done = done;
        }
        cost::WAIT
    }

    /// The work in hand at a batch: turns done and turns it takes.
    pub fn batch_progress(&self) -> Option<(&'static str, u32, u32)> {
        self.brew
            .batch
            .map(|b| (b.recipe.def().name.as_str(), b.done, b.total))
    }

    /// The check at the end of a batch, and what comes of it.
    fn finish_batch(&mut self, id: RecipeId, events: &mut Vec<Event>) {
        let def = id.def();
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = Vec::new();
        if !self.at_camp() {
            modifiers.extend(self.sight_modifier());
        }
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            def.skill,
            def.difficulty,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        if result.success {
            let (kind, n) = def.makes;
            let n = n + result.critical as u32;
            match def.potion {
                Some(potion) => {
                    for _ in 0..n {
                        self.hand_potion(potion, events);
                    }
                }
                None => {
                    self.hand_some(kind, n, events);
                }
            }
            say(
                events,
                if result.critical {
                    format!(
                        "It comes out better than right: {}, and enough over for one more.",
                        def.name
                    )
                } else {
                    format!("It comes out right: {}.", def.name)
                },
            );
            return;
        }
        if !result.fumble {
            say(
                events,
                format!(
                    "It does not take. What went into the {} is wasted.",
                    def.name
                ),
            );
            return;
        }
        let d = recipes();
        match def.fumble {
            Fumble::Nothing => say(
                events,
                format!(
                    "You make a thorough mess of it. What went into the {} is wasted.",
                    def.name
                ),
            ),
            Fumble::Sick => {
                say(
                    events,
                    "It goes wrong in the pot, and you have had your face over it the whole time.",
                );
                self.last_harm = "a batch gone wrong".into();
                self.poison(false, events);
            }
            Fumble::Poisoned => {
                say(
                    events,
                    "The venom spits as it thickens, and some of it finds the split in your thumb.",
                );
                self.last_harm = "a batch gone wrong".into();
                self.poison(true, events);
            }
            Fumble::Scalded => {
                let p = self.player_mut();
                p.stamina = (p.stamina - d.scald).max(0);
                say(
                    events,
                    format!(
                        "The oil boils over your hands ({} stamina), and what is left of it is black.",
                        d.scald
                    ),
                );
            }
            Fumble::Burnt => {
                say(
                    events,
                    "The pot takes light while you are still stopping it. You get it away from you, not quite fast enough.",
                );
                self.last_harm = "a fire pot of your own making".into();
                self.add_wound(Location::Body, Severity::Light, events);
                if self.player().health.wound_points() >= crate::wound::DOWN_AT {
                    self.fall_dying(events);
                }
            }
            Fumble::Spores => {
                say(
                    events,
                    "The mold goes up out of the pot in a cloud before the stopper is in.",
                );
                self.breathe_spores(events);
            }
            Fumble::Loosed => {
                say(
                    events,
                    "The jar cracks in the heat before the salt has taken what is in it.",
                );
                let here = self.player().pos;
                self.loose_swarm(here, events);
            }
            Fumble::Asleep => {
                self.player_mut().health.paralysed = d.asleep_turns;
                say(
                    events,
                    format!(
                        "A breath of the dust comes back at you off the stone. Your knees go, and you sleep where you fall: {}.",
                        turns_text(d.asleep_turns)
                    ),
                );
            }
        }
    }

    // ---- using what is made ----------------------------------------------

    /// What can be done with a carried thing from the making screen.
    /// Whether a thing carried has a use (the Use list's rows).
    pub fn can_use(&self, id: ItemId) -> bool {
        self.use_label(id).is_some()
    }

    pub(crate) fn use_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let d = recipes();
        let health = &self.player().health;
        if let Some(line) = self.load_label(id) {
            return Some(line);
        }
        Some(match self.item(id).kind {
            ItemKind::Rations => self.ration_label(),
            ItemKind::RawMeat | ItemKind::RoastMeat | ItemKind::RawFish | ItemKind::RoastFish => {
                self.meat_label(id)
            }
            kind @ (ItemKind::Berries
            | ItemKind::Mushrooms
            | ItemKind::FieldGreens
            | ItemKind::SmokedMeat
            | ItemKind::Honeycomb) => return self.forage_label(kind),
            ItemKind::SealStone => self.seal_label(),
            ItemKind::Bones => self.bones_label(),
            ItemKind::Letter => (
                "Break the seal on a folded letter".to_string(),
                "It goes in your journal.".to_string(),
                true,
            ),
            ItemKind::Waterskin => self.skin_label(id),
            ItemKind::WoodenMug if self.item(id).fuel == crate::elven::MUG_OF_WATER => {
                (BEER.drink_water.clone(), BEER.water_note.clone(), true)
            }
            kind @ (ItemKind::WoodenMug | ItemKind::BeerSkin) => {
                let label = if kind == ItemKind::WoodenMug {
                    &BEER.drink_mug
                } else {
                    &BEER.drink_skin
                };
                let live = self.item(id).fuel > 0;
                let note = if live { &BEER.note } else { &BEER.empty };
                (label.clone(), note.clone(), live)
            }
            ItemKind::PartedRope => (
                "Splice the parted rope".to_string(),
                "Crafting at Standard, ten turns. A failure wastes the time.".to_string(),
                true,
            ),
            ItemKind::HandMirror | ItemKind::BronzeMirror => {
                let door = self.door_for_mirror().is_some();
                (
                    "Look under the door with the mirror".to_string(),
                    if door {
                        "What stands close beyond it, by your own light, and nothing there knows."
                            .to_string()
                    } else {
                        "There is no shut door beside you.".to_string()
                    },
                    door,
                )
            }
            ItemKind::WoundSalve | ItemKind::CalmingDraught => {
                return self.remedy_label(self.item(id).kind)
            }
            ItemKind::HealingDraught => (
                "Drink a healing draught".to_string(),
                if health.is_down() {
                    "It will stop the dying.".to_string()
                } else if health.wounds.is_empty() {
                    "You have no wound for it to work on.".to_string()
                } else {
                    "Takes one wound point off, a bleeding wound first.".to_string()
                },
                health.is_down() || !health.wounds.is_empty(),
            ),
            ItemKind::Antidote => (
                "Take an antidote".to_string(),
                if health.poison.is_some() {
                    "Ends the poison in you.".to_string()
                } else {
                    "There is no poison in you.".to_string()
                },
                health.poison.is_some(),
            ),
            ItemKind::FlaskOfSpirits => {
                let drunk = self.brew.drank_day == Some(self.day_number());
                (
                    "Drink a flask of spirits".to_string(),
                    if drunk {
                        "You have had today's. More would only dull you.".to_string()
                    } else {
                        format!(
                            "{} dread less, and -1 to Wits checks for {} turns.",
                            d.spirits_dread, d.spirits_turns
                        )
                    },
                    !drunk,
                )
            }
            ItemKind::BrightOil => {
                let lamp = self.lamp_to_fill();
                (
                    "Fill the lamp with bright oil".to_string(),
                    if lamp.is_some() {
                        format!(
                            "A full lamp that lights {} tiles further until it burns dry.",
                            d.bright_radius
                        )
                    } else {
                        "You carry no lamp that is not already burning it.".to_string()
                    },
                    lamp.is_some(),
                )
            }
            kind @ (ItemKind::FirePot | ItemKind::SmokePot | ItemKind::SleepDust) => {
                let dust = kind == ItemKind::SleepDust;
                let reach = if dust { d.dust_reach } else { d.throw_reach };
                let target = self.throw_target(reach, dust);
                let does = match kind {
                    ItemKind::FirePot => format!(
                        "Burns where it lands and the tiles around for {} turns, {} a turn.",
                        d.fire_turns, d.fire_damage
                    ),
                    ItemKind::SmokePot => format!(
                        "Smoke where it lands and around for {} turns: nothing sees through it, and the living choke in it.",
                        d.smoke_turns
                    ),
                    _ => format!(
                        "The living where it lands and around sleep {} turns unless they throw it off.",
                        d.dust_turns
                    ),
                };
                match target {
                    Some(t) => (
                        format!("Throw the {} at the {}", kind.name(), self.actor_name(t)),
                        format!("Marksmanship at Standard. {does}"),
                        true,
                    ),
                    None => (
                        format!("Throw the {}", kind.name()),
                        format!(
                            "There is nothing {}within {reach} tiles to throw it at.",
                            if dust { "living " } else { "" }
                        ),
                        false,
                    ),
                }
            }
            ItemKind::GhostSalt => match (self.spirit_in_reach(), self.whisperer().is_some()) {
                (Some(t), _) => (
                    format!("Throw ghost salt at the {}", self.actor_name(t)),
                    format!(
                        "Marksmanship at Standard. {} damage that a spirit feels in full.",
                        d.salt_damage
                    ),
                    true,
                ),
                (None, true) => (
                    "Throw ghost salt at what follows you".to_string(),
                    format!(
                        "It goes, and nothing like it comes near for {} turns.",
                        d.salt_turns
                    ),
                    true,
                ),
                (None, false) => (
                    "Throw ghost salt".to_string(),
                    format!("There is no spirit within {} tiles.", d.throw_reach),
                    false,
                ),
            },
            kind @ (ItemKind::WeakVenom | ItemKind::StrongVenom) => {
                let blade = self.wielded().0;
                match blade {
                    Some(blade) => (
                        format!(
                            "Put the {} on your {}",
                            kind.name(),
                            self.item(blade).kind.name()
                        ),
                        format!(
                            "The next {} blows that wound something living do more. It is nothing to the dead.",
                            self.venom_doses()
                        ),
                        true,
                    ),
                    None => (
                        format!("Put the {} on a weapon", kind.name()),
                        "You have no weapon in hand to put it on.".to_string(),
                        false,
                    ),
                }
            }
            ItemKind::AlarmLine => {
                let here = self.player().pos;
                let free = !self.brew.lines.contains(&here);
                (
                    "Set an alarm line across the floor here".to_string(),
                    if free {
                        format!(
                            "What walks over it rings it at loudness {}, and you are told.",
                            d.line_loudness
                        )
                    } else {
                        "There is one set here already.".to_string()
                    },
                    free,
                )
            }
            kind if kind.is_artifact() => return self.artifact_label(id),
            kind if kind.is_vessel() => self.drink_label(id),
            _ => return self.goods_label(id).or_else(|| self.oddment_label(id)),
        })
    }

    fn day_number(&self) -> u64 {
        self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
    }

    /// The carried lamp bright oil would go into: one in the hand first.
    fn lamp_to_fill(&self) -> Option<ItemId> {
        let mut lamps: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| crate::oddments::is_lamp(self.item(*i).kind))
            .filter(|i| !self.item(*i).eternal())
            .filter(|i| !(self.item(*i).bright && self.item(*i).fuel > 0))
            .collect();
        lamps.sort_by_key(|i| !matches!(self.item(*i).location, ItemLocation::Equipped(_)));
        lamps.first().copied()
    }

    /// How far a flame lights: its kind's reach, and more on bright oil.
    pub fn flame_radius(&self, id: ItemId) -> Option<i32> {
        let item = self.item(id);
        if let Some(radius) = item.shine() {
            return Some(radius);
        }
        let radius = (item.kind.light_radius()? - self.maze_gloom()).max(1);
        Some(if item.bright {
            radius + recipes().bright_radius
        } else {
            radius
        })
    }

    /// Drinks, swallows or pours out a carried thing, or eats and drinks
    /// what lies within reach.
    pub(crate) fn use_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        if !self.usable_here(id) {
            say(events, "You do not have that to hand.");
            return cost::FREE;
        }
        // Eating off a dead man's table is touching his goods.
        let lying = (!self.carried_items().contains(&id))
            .then(|| self.item_pos(id))
            .flatten();
        let spent = self.use_in_hand(id, events);
        if spent > 0 && lying.is_some() {
            self.handled(lying, Sound::ItemTake, events);
        }
        spent
    }

    fn use_in_hand(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let Some((_, note, live)) = self.use_label(id) else {
            say(
                events,
                "There is nothing to be done with that here and now.",
            );
            return cost::FREE;
        };
        if !live {
            say(events, note);
            return cost::FREE;
        }
        let d = recipes();
        let spent = if self.adjacent_enemies().is_empty() {
            cost::MOVE_ITEM
        } else {
            cost::MOVE_ITEM_IN_A_FIGHT
        };
        if self.wielded().0 == Some(id) && self.must_load() {
            return self.load_weapon(events);
        }
        if let Some(spent) = self.use_artifact(id, events) {
            return spent;
        }
        if let Some(spent) = self.use_oddment(id, events) {
            return spent;
        }
        if self.item(id).kind.is_vessel() {
            return self.drink_potion(id, events);
        }
        if let Some(spent) = self.use_goods(id, events) {
            return spent;
        }
        match self.item(id).kind {
            ItemKind::Rations => return self.eat_ration(id, events),
            ItemKind::RawMeat | ItemKind::RoastMeat | ItemKind::RawFish | ItemKind::RoastFish => {
                return self.eat_meat(id, events)
            }
            ItemKind::Berries
            | ItemKind::Mushrooms
            | ItemKind::FieldGreens
            | ItemKind::SmokedMeat
            | ItemKind::Honeycomb => return self.eat_forage(id, events),
            ItemKind::SealStone => return self.set_seal(id, events),
            ItemKind::Bones => return self.lay_bones(id, events),
            ItemKind::Letter => {
                self.use_up(id);
                self.read_letter(events);
                return cost::WAIT;
            }
            ItemKind::Waterskin => return self.use_skin(id, events),
            ItemKind::WoodenMug if self.item(id).fuel == crate::elven::MUG_OF_WATER => {
                self.items[id.0 as usize].fuel = 0;
                self.drink_water();
                say(events, &BEER.drank_water);
                return crate::provisions::rules().drink_turns * cost::STEP;
            }
            ItemKind::WoodenMug | ItemKind::BeerSkin => {
                let vessel = &mut self.items[id.0 as usize];
                vessel.fuel -= 1;
                let line = if vessel.kind == ItemKind::WoodenMug {
                    &BEER.drank_mug
                } else if vessel.fuel == 0 {
                    vessel.kind = ItemKind::Waterskin;
                    &BEER.drained
                } else {
                    &BEER.drank_skin
                };
                self.enjoy_beer();
                say(events, line);
                return crate::provisions::rules().drink_turns * cost::STEP;
            }
            ItemKind::PartedRope => return self.splice(id, events),
            ItemKind::HandMirror | ItemKind::BronzeMirror => return self.look_under(events),
            ItemKind::WoundSalve => {
                self.use_up(id);
                self.use_salve(events);
            }
            ItemKind::CalmingDraught => {
                self.use_up(id);
                self.drink_calm(events);
            }
            ItemKind::HealingDraught => {
                self.use_up(id);
                let health = &mut self.player_mut().health;
                if health.is_down() {
                    health.dying = None;
                    health.stabilised = true;
                    say(
                        events,
                        "You get the draught down between one breath and the next. The cold goes out of your hands. You will live, but you are in no state to fight.",
                    );
                    self.add_dread(crate::dread::MORTAL_WOUND, events);
                    return spent;
                }
                // A wound that bleeds first, then a light one, then
                // whatever there is.
                let bleeding = health.wounds.iter().position(|w| {
                    w.location == Location::Body && w.severity == Severity::Serious && !w.treated
                });
                let light = health
                    .wounds
                    .iter()
                    .position(|w| w.severity == Severity::Light);
                let index = bleeding.or(light).unwrap_or(0);
                let wound = health.wounds[index];
                match wound.severity {
                    Severity::Light => {
                        self.remove_wound(index);
                        say(
                            events,
                            crate::wound::RECOVERY
                                .draught
                                .replace("{place}", wound.location.name()),
                        );
                    }
                    Severity::Serious => {
                        self.change_wound_severity(index, Severity::Light);
                        say(
                            events,
                            format!(
                                "The draught is bitter and warm all the way down. The serious wound to the {} draws together{}: a light one now.",
                                wound.location.name(),
                                if bleeding.is_some() {
                                    " and the bleeding stops"
                                } else {
                                    ""
                                }
                            ),
                        );
                    }
                }
            }
            ItemKind::Antidote => {
                self.use_up(id);
                self.player_mut().health.poison = None;
                say(
                    events,
                    "You get the antidote down. It is bitter, and it works: the poison is done with you.",
                );
            }
            ItemKind::FlaskOfSpirits => {
                self.use_up(id);
                self.enjoy_spirits();
                self.brew.drank_day = Some(self.day_number());
                self.brew.tipsy_until = self.turn() + d.spirits_turns as u64;
                self.player_mut().character.set_tipsy(true);
                let p = self.player_mut();
                let eased = d.spirits_dread.min(p.dread).max(0);
                p.dread -= eased;
                say(
                    events,
                    format!(
                        "It burns going down and goes on burning. The barrow is a little further off than it was ({eased} dread less), and so are your wits."
                    ),
                );
            }
            ItemKind::BrightOil => {
                let Some(lamp) = self.lamp_to_fill() else {
                    return cost::FREE;
                };
                self.use_up(id);
                let item = &mut self.items[lamp.0 as usize];
                item.fuel = item.kind.burn_turns();
                item.bright = true;
                say(
                    events,
                    "You empty the lamp and fill it with the bright oil. It will burn whiter and reach further.",
                );
                self.refresh_sight();
                return cost::REFILL;
            }
            ItemKind::FirePot | ItemKind::SmokePot | ItemKind::SleepDust => {
                return self.throw_pot(id, events);
            }
            ItemKind::GhostSalt => return self.throw_salt(id, events),
            kind @ (ItemKind::WeakVenom | ItemKind::StrongVenom) => {
                let Some(blade) = self.wielded().0 else {
                    return cost::FREE;
                };
                self.use_up(id);
                self.brew.venom = Some(Venom {
                    item: blade,
                    strong: kind == ItemKind::StrongVenom,
                    doses: self.venom_doses(),
                });
                say(
                    events,
                    format!(
                        "You draw the {} down the {} and let it dry to a dull shine.",
                        kind.name(),
                        self.item(blade).kind.name()
                    ),
                );
            }
            ItemKind::AlarmLine => {
                let here = self.player().pos;
                self.use_up(id);
                self.brew.lines.push(here);
                say(
                    events,
                    "You string the line ankle high across the floor and hang its clapper where a touch will set it going.",
                );
                return cost::REFILL;
            }
            _ => return cost::FREE,
        }
        spent
    }

    // ---- thrown and set ----------------------------------------------------

    pub fn fires(&self) -> &[Patch] {
        &self.brew.fires
    }

    pub fn smokes(&self) -> &[Patch] {
        &self.brew.smokes
    }

    pub fn salt_lines(&self) -> &[Patch] {
        &self.brew.salt
    }

    pub fn alarm_lines(&self) -> &[GridPos] {
        &self.brew.lines
    }

    pub fn venom(&self) -> Option<Venom> {
        self.brew.venom
    }

    /// Whether a fire pot, oil or a spell burns on a cell.
    pub fn burning(&self, pos: GridPos) -> bool {
        self.brew.fires.iter().any(|f| f.covers(pos))
            || self.small_fires().iter().any(|f| f.pos == pos)
    }

    /// Whether a smoke pot's cloud hangs over a cell.
    pub fn smoky(&self, pos: GridPos) -> bool {
        !self.brew.smokes.is_empty() && self.brew.smokes.iter().any(|f| f.covers(pos))
    }

    /// Whether a cell is wall or rock, where neither fire nor smoke is
    /// drawn.
    pub fn blocks_way(&self, pos: GridPos) -> bool {
        !self.levels[pos.level].tile(pos.x, pos.y).is_walkable()
    }

    /// Whether a line of ghost salt lies on a cell.
    pub fn salted(&self, pos: GridPos) -> bool {
        self.brew.salt.iter().any(|s| s.pos == pos)
    }

    /// The nearest thing worth throwing at within so many tiles, in
    /// plain view: what hunts the looter first.
    fn throw_target(&self, reach: u32, living: bool) -> Option<ActorId> {
        let here = self.player().pos;
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && !a.freed
                    && self.hand_of(*id).is_none()
                    && self
                        .gang_of(*id)
                        .is_none_or(|g| self.gangs[g].standing == crate::faction::Standing::Foes)
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= reach
                    && self.is_visible(a.pos)
                    && (a.revealed || a.mind.state != State::Dormant)
                    && self.in_plain_view(here, a.pos)
                    && a.kind
                        .stats()
                        .is_some_and(|s| !living || s.family.is_flesh())
            })
            .min_by_key(|(id, a)| (a.mind.state != State::Hunting, a.pos.distance(here), id.0))
            .map(|(id, _)| id)
    }

    fn spirit_in_reach(&self) -> Option<ActorId> {
        let here = self.player().pos;
        let reach = recipes().throw_reach;
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= reach
                    && self.is_visible(a.pos)
                    && a.kind
                        .stats()
                        .is_some_and(|s| s.family == Family::Spirit || s.traits.spirit)
            })
            .min_by_key(|(id, a)| (a.pos.distance(here), id.0))
            .map(|(id, _)| id)
    }

    /// The throw itself: Marksmanship at Standard. A miss by 1 or 2 still
    /// lands where it was meant to.
    pub(crate) fn throw_roll(&mut self, events: &mut Vec<Event>) -> (bool, bool) {
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Marksmanship,
            Difficulty::Standard,
            modifiers,
        );
        let near = !result.fumble && result.total + 2 >= result.target;
        let hit = result.success;
        events.push(Event::Check(result));
        (hit, hit || near)
    }

    /// Throws a pot or a pinch of dust at the nearest thing in reach.
    fn throw_pot(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let d = recipes();
        let kind = self.item(id).kind;
        let dust = kind == ItemKind::SleepDust;
        let reach = if dust { d.dust_reach } else { d.throw_reach };
        let Some(target) = self.throw_target(reach, dust) else {
            say(
                events,
                format!("There is nothing within {reach} tiles to throw it at."),
            );
            return cost::FREE;
        };
        let aim = self.actor(target).pos;
        let name = self.actor_name(target);
        self.use_up(id);
        let (_, lands) = self.throw_roll(events);
        let at = if lands { aim } else { self.goes_wide(aim) };
        let wide = if lands {
            format!("at the {name}'s feet")
        } else {
            format!("wide of the {name}")
        };
        self.make_noise(
            at,
            crate::noise::loud::FIGHT,
            Sound::PotBreak,
            ActorId::PLAYER,
            true,
            events,
        );
        let now = self.turn();
        match kind {
            ItemKind::FirePot => {
                let had = self.molds.len();
                self.land_firepot(at, events);
                say(
                    events,
                    format!(
                        "The pot bursts {wide} and the oil goes up in a sheet of fire three tiles across.{}",
                        if self.molds.len() < had {
                            " The mold there blackens and is gone."
                        } else {
                            ""
                        }
                    ),
                );
            }
            ItemKind::SmokePot => {
                self.brew.smokes.push(Patch {
                    pos: at,
                    until: now + d.smoke_turns,
                });
                say(
                    events,
                    format!(
                        "The pot bursts {wide} and a grey-green smoke rolls out of it, thick as wool."
                    ),
                );
            }
            _ => {
                say(
                    events,
                    format!("The dust opens {wide} in a pale cloud and hangs a moment."),
                );
                self.dust_falls(at, events);
            }
        }
        self.refresh_sight();
        cost::STEP
    }

    /// A tile beside the one that was aimed at, for a throw that missed.
    pub(crate) fn goes_wide(&mut self, aim: GridPos) -> GridPos {
        let round: Vec<GridPos> = Dir8::ALL
            .into_iter()
            .map(|dir| aim.offset(dir.delta().0, dir.delta().1))
            .filter(|p| self.is_passable(*p))
            .collect();
        if round.is_empty() {
            aim
        } else {
            round[self.play_rng.range(0, round.len() as i32 - 1) as usize]
        }
    }

    /// Sleep dust over a tile and the eight around it.
    pub(crate) fn dust_falls(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let d = recipes();
        let patch = Patch { pos: at, until: 0 };
        let under: Vec<ActorId> = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && patch.covers(a.pos))
            .map(|(id, _)| id)
            .collect();
        for id in under {
            let Some(stats) = self.actor(id).kind.stats() else {
                continue;
            };
            let name = self.actor_name(id);
            if !stats.family.is_flesh() {
                say(
                    events,
                    format!("The {name} has no breath to draw it in with."),
                );
                continue;
            }
            let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6) + stats.might;
            if roll >= Difficulty::Hard.target() {
                say(events, format!("The {name} shakes its head clear of it."));
                if self.actor(id).mind.state.is_unaware() {
                    self.start_hunting(id, false, events);
                }
                continue;
            }
            let until = self.time + d.dust_turns * crate::schedule::TURN;
            let actor = &mut self.actors[id.0 as usize];
            actor.mind.state = State::Dormant;
            actor.mind.last_known = None;
            actor.grabbing = false;
            actor.next_time = actor.next_time.max(until);
            say(
                events,
                format!(
                    "The {name} breathes it in, sways, and goes down asleep: {} turns, unless it is hurt.",
                    d.dust_turns
                ),
            );
        }
        if patch.covers(self.player().pos) {
            let character = self.player().character.clone();
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Brawn,
                Difficulty::Hard,
                Vec::new(),
            );
            let held = result.success;
            events.push(Event::Check(result));
            if held {
                say(
                    events,
                    "Some of it comes your way. You hold your breath until it settles.",
                );
            } else {
                self.player_mut().health.paralysed = d.asleep_turns;
                say(
                    events,
                    format!(
                        "Some of it comes your way, and that is enough. You sleep where you fall: {}.",
                        turns_text(d.asleep_turns)
                    ),
                );
            }
        }
    }

    /// A handful of ghost salt at a spirit, or at what follows unseen.
    fn throw_salt(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let d = recipes();
        if let Some(target) = self.spirit_in_reach() {
            let name = self.actor_name(target);
            self.use_up(id);
            let (hit, _) = self.throw_roll(events);
            if !hit {
                say(
                    events,
                    format!("The salt scatters across the floor short of the {name}."),
                );
                return cost::STEP;
            }
            let stats = self.actor(target).kind.stats().expect("spirits have stats");
            let mut line = format!(
                "The salt goes through the {name} like shot through smoke: {}. ",
                d.salt_damage
            );
            let hits = match crate::wound::classify(d.salt_damage, stats.threshold) {
                Hurt::None => {
                    line += "It does not seem to feel it.";
                    0
                }
                Hurt::Graze(_) | Hurt::Light => {
                    line += &format!("The {name} tears and thins.");
                    1
                }
                Hurt::Serious => {
                    line += &format!("The {name} comes half apart.");
                    2
                }
                Hurt::Mortal => {
                    line += "It is enough.";
                    stats.hits
                }
            };
            say(events, line);
            self.hurt_creature(target, hits, events);
            return cost::STEP;
        }
        if self.whisperer().is_some() {
            self.use_up(id);
            say(
                events,
                "You throw the salt over your shoulder at the place where the dark is thickest.",
            );
            self.salt_voice();
            self.whisperer_goes(events);
            self.brew.salted_until = self.turn() + d.salt_turns;
            return cost::STEP;
        }
        say(
            events,
            format!("There is no spirit within {} tiles.", d.throw_reach),
        );
        cost::FREE
    }

    /// Lays a line of ghost salt on the tile underfoot.
    pub(crate) fn lay_salt(&mut self, events: &mut Vec<Event>) -> u32 {
        let d = recipes();
        let Some((salt, _)) = self.best_tool(ItemKind::GhostSalt) else {
            say(events, "You have no ghost salt.");
            return cost::FREE;
        };
        let here = self.player().pos;
        if self.salted(here) {
            say(events, "There is a line of it here already.");
            return cost::FREE;
        }
        self.use_up(salt);
        self.brew.salt.push(Patch {
            pos: here,
            until: self.turn() + d.salt_turns,
        });
        say(
            events,
            format!(
                "You pour a line of the grey salt across the floor from wall to wall. No spirit will cross it for {} turns.",
                d.salt_turns
            ),
        );
        cost::REFILL
    }

    /// Whether a creature will not step onto a cell for the salt or the
    /// fire on it: salt stops a spirit, and only the mindless dead and
    /// spirits walk into fire.
    pub(crate) fn barred(&self, id: ActorId, to: GridPos) -> bool {
        let Some(stats) = self.actor(id).kind.stats() else {
            return false;
        };
        if self.below_barred(id, to) {
            return true;
        }
        let spirit = stats.family == Family::Spirit || stats.traits.spirit;
        if spirit {
            return self.salted(to);
        }
        stats.family != Family::Risen && self.burning(to) && !self.burning(self.actor(id).pos)
    }

    /// Whether the smoke has a creature coughing where it stands.
    pub(crate) fn choking(&self, id: ActorId) -> bool {
        let actor = self.actor(id);
        self.smoky(actor.pos) && actor.kind.stats().is_some_and(|s| s.family.is_flesh())
    }

    /// Something has walked onto a cell: an alarm line there rings.
    pub(crate) fn trip_line(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        self.treads_on_caltrops(id, to, events);
        let Some(n) = self.brew.lines.iter().position(|l| *l == to) else {
            return;
        };
        self.brew.lines.remove(n);
        self.spawn_item(ItemKind::AlarmLine, ItemLocation::Ground(to));
        self.make_noise(
            to,
            recipes().line_loudness,
            Sound::TrapSpring,
            id,
            false,
            events,
        );
        say(
            events,
            "Your alarm line rings: something has walked through it.",
        );
    }

    /// Venom on the blade that has just wounded something: the hits it
    /// adds, if what was wounded is alive to feel it.
    /// How many wounding blows a coat of venom lasts: twice as many for
    /// one who knows how to lay it on (Lasting coat).
    pub fn venom_doses(&self) -> u8 {
        let doses = recipes().venom_doses;
        if self.perk(crate::perk::Perk::LastingCoat) {
            doses * 2
        } else {
            doses
        }
    }

    pub(crate) fn venom_bites(
        &mut self,
        target: ActorId,
        with: Option<ItemId>,
        events: &mut Vec<Event>,
    ) -> u32 {
        let d = recipes();
        let Some(venom) = self.brew.venom else {
            return 0;
        };
        if Some(venom.item) != with {
            return 0;
        }
        let living = self
            .actor(target)
            .kind
            .stats()
            .is_some_and(|s| s.family.is_flesh());
        if !living {
            return 0;
        }
        let left = venom.doses.saturating_sub(1);
        self.brew.venom = (left > 0).then_some(Venom {
            doses: left,
            ..venom
        });
        let name = self.actor_name(target);
        say(
            events,
            format!(
                "The venom on the blade is in the {name} now{}.",
                if left == 0 {
                    ", and that was the last of it"
                } else {
                    ""
                }
            ),
        );
        if venom.strong {
            d.strong_venom_hits
        } else {
            d.weak_venom_hits
        }
    }

    /// Fire and smoke over the turns that have just gone by.
    fn burn_and_choke(&mut self, turns: u32, events: &mut Vec<Event>) {
        let d = recipes();
        let now = self.turn();
        let here = self.player().pos;
        if !self.fires().is_empty() || !self.small_fires().is_empty() {
            self.fire_takes(events);
            // Burning oil and spell flames can overlap a fire pot. Count
            // each turn of fire once per victim, including during long work.
            let ticks_at = |p: GridPos| {
                let until = self
                    .fires()
                    .iter()
                    .filter(|f| f.covers(p))
                    .chain(self.small_fires().iter().filter(|f| f.pos == p))
                    .map(|f| f.until)
                    .max()
                    .unwrap_or_default();
                let gone = now.saturating_sub(until);
                (turns as u64).saturating_sub(gone).min(d.fire_turns) as u32
            };
            let player_ticks = ticks_at(here);
            let inside: Vec<(ActorId, u32)> = self
                .actors()
                .filter(|(id, a)| *id != ActorId::PLAYER && a.alive)
                .map(|(id, a)| (id, ticks_at(a.pos)))
                .filter(|(_, ticks)| *ticks > 0)
                .collect();
            for (id, ticks) in inside {
                let Some(stats) = self.actor(id).kind.stats() else {
                    continue;
                };
                if self.is_alight(id) {
                    continue;
                }
                let name = self.actor_name(id);
                let spirit = stats.family == Family::Spirit || stats.traits.spirit;
                let each = if spirit {
                    d.fire_damage / 2
                } else if stats.traits.burns {
                    d.fire_damage * 2
                } else {
                    d.fire_damage
                };
                let hits = match crate::wound::classify(each, stats.threshold) {
                    Hurt::None => 0,
                    Hurt::Graze(_) | Hurt::Light => 1,
                    Hurt::Serious => 2,
                    Hurt::Mortal => stats.hits,
                } * ticks;
                if hits == 0 {
                    continue;
                }
                if self.is_visible(self.actor(id).pos) {
                    say(events, format!("The {name} burns."));
                }
                self.hurt_creature(id, hits, events);
            }
            if player_ticks > 0 && self.player().alive && !self.fire_is_nothing(events) {
                for _ in 0..player_ticks.min(3) {
                    if !self.player().alive || self.player().health.is_down() {
                        break;
                    }
                    say(events, "You are standing in the fire.");
                    self.last_harm = if self.fires().iter().any(|f| f.covers(here)) {
                        "a fire pot's fire".into()
                    } else {
                        crate::liquids::fire_cause().into()
                    };
                    let location = Location::from_d6(self.play_rng.range(1, 6) as u32);
                    self.hurt_player_with(
                        d.fire_damage,
                        location,
                        ActorKind::Looter,
                        false,
                        events,
                    );
                }
            }
        }
        if self
            .brew
            .smokes
            .iter()
            .any(|s| s.covers(here) && s.until > now)
            && !self.under(crate::potions::Potion::ClearBreath)
        {
            let p = self.player_mut();
            if p.stamina > 0 {
                p.stamina -= 1;
                say(events, "The smoke has you coughing (1 stamina).");
            }
        }
        let had = (
            self.brew.fires.len() + self.small_fires().len(),
            self.brew.smokes.len(),
            self.brew.salt.len(),
        );
        self.brew.fires.retain(|f| f.until > now);
        self.expire_small_fires(now);
        self.brew.smokes.retain(|f| f.until > now);
        self.brew.salt.retain(|f| f.until > now);
        if self.brew.fires.len() + self.small_fires().len() < had.0 {
            say(events, "The fire burns down to a black stain on the stone.");
        }
        if self.brew.smokes.len() < had.1 {
            say(events, "The smoke thins and is gone.");
        }
        if self.brew.salt.len() < had.2 {
            say(
                events,
                "A line of ghost salt has gone dull and is only salt now.",
            );
        }
        if had
            != (
                self.brew.fires.len() + self.small_fires().len(),
                self.brew.smokes.len(),
                self.brew.salt.len(),
            )
        {
            self.refresh_sight();
        }
    }

    /// What wears off with the turns.
    pub(crate) fn brew_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        self.burn_and_choke(turns, events);
        if self.brew.tipsy_until != 0 && self.brew.tipsy_until <= self.turn() {
            self.brew.tipsy_until = 0;
            self.player_mut().character.set_tipsy(false);
            say(events, "Your head clears of the drink.");
        }
    }

    // ---- the making screen -------------------------------------------------

    /// What can be gathered, used and made, as lines for the screen.
    pub fn making_rows(&self) -> Vec<MakeRow> {
        let d = recipes();
        let mut rows = Vec::new();
        for g in self.gatherable() {
            let (turns, note) = match g {
                Gather::Herbs => (d.herb_turns, "Lore at Easy.".to_string()),
                Gather::Gland => (
                    d.gland_turns,
                    "Poisons at Standard. A slip spoils it.".to_string(),
                ),
                Gather::Mold => (
                    d.mold_turns,
                    "Poisons at Hard. A slip bursts the patch.".to_string(),
                ),
                Gather::Cloth => (d.cloth_turns, format!("{} dread.", d.cloth_dread)),
            };
            rows.push(MakeRow {
                label: g.label().to_string(),
                price: turns_text(turns),
                note,
                live: true,
                act: Action::Gather(g),
            });
        }
        let mut seen = Vec::new();
        let mut drinks = std::collections::BTreeSet::new();
        for id in self.carried_items() {
            let item = self.item(id);
            let kind = item.kind;
            if seen.contains(&kind) {
                continue;
            }
            if let Some((label, note, live)) = self.use_label(id) {
                // Empty mugs and part-used skins must not hide full ones.
                let price = if matches!(kind, ItemKind::WoodenMug | ItemKind::BeerSkin) {
                    item.beer_name()
                } else if let Some(c) = item.contents() {
                    // One row for each draught, however many vials of it.
                    if !drinks.insert(c.potion) {
                        continue;
                    }
                    format!("have {}", self.carried_draughts(c.potion))
                } else {
                    seen.push(kind);
                    format!("have {}", self.carried_count(kind))
                };
                rows.push(MakeRow {
                    label,
                    price,
                    note,
                    live,
                    act: Action::UseItem(id),
                });
            }
        }
        rows.extend(self.repair_rows());
        rows.extend(self.testament_rows());
        rows.extend(self.snare_rows());
        if self.carried_count(ItemKind::GhostSalt) > 0 {
            let here = self.player().pos;
            rows.push(MakeRow {
                label: "Lay a line of ghost salt here".to_string(),
                price: format!("have {}", self.carried_count(ItemKind::GhostSalt)),
                note: if self.salted(here) {
                    "There is a line of it here already.".to_string()
                } else {
                    format!("No spirit crosses this tile for {} turns.", d.salt_turns)
                },
                live: !self.salted(here),
                act: Action::LaySalt,
            });
        }
        rows.extend(
            self.building_place()
                .into_iter()
                .flat_map(|p| self.outdoor_rows(p)),
        );
        let camp = self.at_camp();
        for id in RecipeId::ALL {
            let def = id.def();
            if def.potion.is_some_and(|p| !self.knows_potion(p)) {
                continue;
            }
            let needs: Vec<String> = def
                .needs
                .iter()
                .map(|(kind, n)| {
                    format!("{} (have {})", kind.counted(*n), self.carried_count(*kind))
                })
                .chain(
                    def.trinket
                        .then(|| "a ring, brooch or arm ring".to_string()),
                )
                .collect();
            let check = format!("{} at {}", def.skill.name(), def.difficulty.name());
            if let Some(batch) = self.resumable(id) {
                rows.push(MakeRow {
                    label: format!("Go on with the {}", def.name),
                    price: format!("{} of {}", batch.done, batch.total),
                    note: format!("{check}. What went into it is already in the pot."),
                    live: !def.fire || self.flame_beside(),
                    act: Action::Make(id),
                });
                continue;
            }
            let wants = self.recipe_wants(id);
            // What is worn goes last, and the looter is told when it goes.
            let worn: Vec<&str> = def
                .needs
                .iter()
                .filter(|(kind, n)| self.carried_count(*kind) >= *n && self.loose_count(*kind) < *n)
                .map(|(kind, _)| kind.name())
                .collect();
            let off_the_back = if wants.is_none() && !worn.is_empty() {
                format!(
                    " It will take the {} you are wearing.",
                    worn.join(" and the ")
                )
            } else {
                String::new()
            };
            rows.push(MakeRow {
                label: format!("Make {}", def.name),
                price: if camp {
                    "an evening".to_string()
                } else {
                    turns_text(def.turns)
                },
                note: format!(
                    "{check}. Takes {}.{}{off_the_back}",
                    needs.join(", "),
                    wants.as_ref().map_or(String::new(), |w| format!(" {w}"))
                ),
                live: wants.is_none(),
                act: Action::Make(id),
            });
        }
        // What can be done now comes first.
        rows.sort_by_key(|r| !r.live);
        rows
    }

    /// Hands the looter one bundle of a kind: for tests and the scripted
    /// run.
    pub fn give(&mut self, kind: ItemKind) -> bool {
        self.hand(Find::plain(kind), &mut Vec::new()).is_some()
    }

    /// Count connected fires. A pot beside an obstacle leaves a group
    /// of individual burning cells instead of a whole three-by-three patch.
    fn fire_count(&self) -> usize {
        let mut left: std::collections::HashSet<_> = self
            .fires()
            .iter()
            .flat_map(|f| self.splash_cells(f.pos))
            .chain(self.small_fires().iter().map(|f| f.pos))
            .collect();
        let mut count = 0;
        while let Some(&start) = left.iter().next() {
            count += 1;
            let mut frontier = vec![start];
            while let Some(cell) = frontier.pop() {
                if left.remove(&cell) {
                    frontier.extend(self.splash_cells(cell));
                }
            }
        }
        count
    }

    /// The state of the looter's stores in a line, for the scripted run.
    pub fn making_line(&self) -> String {
        let kinds = [
            ItemKind::BogHerbs,
            ItemKind::SpiderGland,
            ItemKind::GraveMold,
            ItemKind::Plank,
            ItemKind::BurialCloth,
            ItemKind::HealingDraught,
            ItemKind::Antidote,
            ItemKind::Torch,
            ItemKind::Bandage,
            ItemKind::BrightOil,
            ItemKind::FlaskOfSpirits,
        ];
        let have: Vec<String> = kinds
            .into_iter()
            .map(|k| (k, self.carried_count(k)))
            .filter(|(_, n)| *n > 0)
            .map(|(k, n)| format!("{n} {}", k.name()))
            .collect();
        format!(
            "carried: {}; batch: {}; tipsy: {}; working: {}; fires {} smokes {} salt {} lines {} venom {}",
            if have.is_empty() {
                "nothing".to_string()
            } else {
                have.join(", ")
            },
            self.batch_progress()
                .map_or("none".to_string(), |(name, done, total)| format!(
                    "{name} {done}/{total}"
                )),
            self.brew.tipsy_until != 0,
            self.task.is_some(),
            self.fire_count(),
            self.brew.smokes.len(),
            self.brew.salt.len(),
            self.brew.lines.len(),
            self.brew.venom.map_or(0, |v| v.doses)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::camp::Trader;
    use crate::entity::EquipSlot;
    use crate::field::SURFACE;

    const ROOM: &[&str] = &[
        "##########",
        "#@.......#",
        "#........#",
        "#........#",
        "##########",
    ];

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn world() -> World {
        let mut w = World::from_rows(ROOM, Background::Thief, 3);
        w.no_wandering = true;
        w.player_mut().dread = 0;
        light_up(&mut w);
        w
    }

    fn light_up(w: &mut World) {
        let bag = w.player_bag().expect("a bag");
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Container(bag))
            .expect("room for a torch");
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
        w.refresh_sight();
    }

    fn snuff(w: &mut World) {
        for id in w.lit_carried() {
            w.items[id.0 as usize].lit = false;
        }
        w.refresh_sight();
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Seeds the dice of play so that the next two d6 are these.
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    fn stock(w: &mut World, kind: ItemKind, n: u32) {
        for _ in 0..n {
            assert!(w.give(kind), "{kind:?}");
        }
    }

    /// Works at the batch in hand until it is done, with the dice set
    /// for the check at the end of it.
    fn see_it_through(w: &mut World, roll: (i32, i32)) -> String {
        let mut said = String::new();
        for _ in 0..1_000 {
            if w.task().is_none() {
                break;
            }
            if w.batch_progress()
                .is_some_and(|(_, done, total)| done + 1 >= total)
            {
                dice(w, roll);
            }
            said += &messages(&w.perform(Action::Continue));
            said.push('\n');
        }
        assert!(w.task().is_none(), "the batch never ended");
        said
    }

    fn make(w: &mut World, id: RecipeId, roll: (i32, i32)) -> String {
        let mut said = messages(&w.perform(Action::Make(id)));
        said.push('\n');
        said + &see_it_through(w, roll)
    }

    #[test]
    fn beer_leaves_the_mug_and_an_empty_one_does_not_hide_a_second_drink() {
        let b = Background::Thief;
        let mut w = World::new_practice(9, "Ada", b.character(), Some(b));
        w.start_at_camp(300);
        let bag = ItemLocation::Container(w.player_bag().unwrap());
        let a = w.spawn_item(ItemKind::WoodenMug, bag).unwrap();
        let b = w.spawn_item(ItemKind::WoodenMug, bag).unwrap();
        let before = w.turn();
        let drink = u64::from(crate::provisions::rules().drink_turns);
        assert_eq!(w.item(a).display_name(), BEER.mug);
        w.perform(Action::UseItem(a));
        assert_eq!(w.turn(), before + drink);
        assert_eq!(w.item(a).location, bag);
        assert_eq!(w.item(a).display_name(), BEER.empty_mug);
        assert_eq!(w.mood(), 1);
        let rows = w.making_rows();
        assert!(
            rows.windows(2).all(|r| r[0].live >= r[1].live),
            "what can be done comes first"
        );
        let row = |id| rows.iter().find(|r| r.act == Action::UseItem(id)).unwrap();
        assert!(!row(a).live);
        assert!(row(b).live);
        let said = messages(&w.perform(row(a).act));
        assert!(said.contains(&BEER.empty));
        assert_eq!(w.turn(), before + drink);
        assert_eq!(w.item(b).fuel, 1);
        w.perform(row(b).act);
        assert_eq!(w.turn(), before + drink * 2);
        assert_eq!(w.mood(), 1);
        assert_eq!(w.item(b).fuel, 0);
    }

    #[test]
    fn beer_keeps_across_saves_and_the_last_drink_returns_the_empty_skin() {
        use crate::liquids::{Liquid, LiquidAction};
        use crate::ritual::Ritual;
        let mut w = world();
        w.qa_supply_kit();
        assert!(w.missing_materials(Ritual::WardTheThreshold).is_none());
        let mut skin = None;
        for id in w.carried_items() {
            if w.item(id).kind == ItemKind::Waterskin {
                w.items[id.0 as usize].kind = ItemKind::BeerSkin;
                skin = Some(id);
            }
        }
        let skin = skin.unwrap();
        let bag = ItemLocation::Container(w.player_bag().unwrap());
        let jar = w.spawn_item(ItemKind::Amphora, bag).unwrap();
        let full = w.item(skin).fuel;
        assert!(w.missing_materials(Ritual::WardTheThreshold).is_some());
        let before = w.turn();
        w.perform(Action::Liquid(LiquidAction::Fill(jar, Liquid::Water)));
        assert_eq!(w.turn(), before);
        assert_eq!(w.amphora_contents(jar), None);
        assert_eq!(w.item(skin).fuel, full);
        w.perform(Action::UseItem(skin));
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(w.item(skin).fuel, full - 1);
        for left in (1..full).rev() {
            assert_eq!(w.item(skin).kind, ItemKind::BeerSkin);
            assert_eq!(w.item(skin).fuel, left);
            assert!(w.item(skin).display_name().contains("beer"));
            w.perform(Action::UseItem(skin));
        }
        assert_eq!(w.item(skin).kind, ItemKind::Waterskin);
        assert_eq!(w.item(skin).fuel, 0);
        assert_eq!(w.mood(), 1);
        w.qa_provisions("water");
        w.perform(Action::UseItem(skin));
        assert_eq!(w.item(skin).fuel, full);
    }

    #[test]
    fn the_file_holds_every_recipe_and_nothing_is_made_of_nothing() {
        let d = recipes();
        assert_eq!(d.recipes.len(), RecipeId::ALL.len());
        for id in RecipeId::ALL {
            let def = id.def();
            assert!(!def.needs.is_empty(), "{id:?}");
            assert_eq!(RecipeId::from_id(&format!("{id:?}")), Some(id));
            // Brews, poisons, meat, wax and fat want the fire; other work
            // for the hands does not.
            assert_eq!(
                def.fire,
                def.skill != Skill::Crafting
                    || matches!(
                        id,
                        RecipeId::BrightOil
                            | RecipeId::RoastMeat
                            | RecipeId::RoastFish
                            | RecipeId::WatchCandles
                            | RecipeId::Grease
                    )
            );
        }
        assert!(BrewData::parse("(recipes: [])").is_err());
    }

    #[test]
    fn linen_comes_off_the_dead_once_and_costs_a_point_of_dread() {
        let mut w = world();
        let coffin = w.spawn_structure(StructureKind::Coffin, at(2, 1));
        assert!(w.gatherable().is_empty(), "the lid is still on");
        w.structures[coffin.0 as usize].state = OpenState::Open;
        assert_eq!(w.gatherable(), vec![Gather::Cloth]);
        let turn = w.turn();
        let said = messages(&w.perform(Action::Gather(Gather::Cloth)));
        assert!(said.contains("length of linen"), "{said}");
        assert_eq!(w.carried_count(ItemKind::BurialCloth), 1);
        assert_eq!(w.player().dread, recipes().cloth_dread);
        assert_eq!(w.turn() - turn, recipes().cloth_turns as u64);
        assert!(w.gatherable().is_empty());
        assert!(messages(&w.perform(Action::Gather(Gather::Cloth))).contains("no wrappings"));
    }

    #[test]
    fn a_dead_spider_gives_up_one_gland_to_a_steady_knife() {
        let mut w = world();
        let spider = w.spawn_actor(ActorKind::CryptSpider, at(2, 1)).unwrap();
        assert!(w.gatherable().is_empty(), "it is still alive");
        w.actors[spider.0 as usize].alive = false;
        assert_eq!(w.gatherable(), vec![Gather::Gland]);
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Gather(Gather::Gland)));
        assert!(said.contains("lift the gland out whole"), "{said}");
        assert_eq!(w.carried_count(ItemKind::SpiderGland), 1);
        assert!(w.gatherable().is_empty());

        // A slip spoils it, and a bad slip poisons the hand that slipped.
        let mut w = world();
        let spider = w.spawn_actor(ActorKind::CryptSpider, at(2, 1)).unwrap();
        w.actors[spider.0 as usize].alive = false;
        dice(&mut w, (1, 1));
        let said = messages(&w.perform(Action::Gather(Gather::Gland)));
        assert!(said.contains("splits under the knife"), "{said}");
        assert_eq!(w.carried_count(ItemKind::SpiderGland), 0);
        assert!(said.contains("Weak poison"), "{said}");
        assert!(w.gatherable().is_empty());
    }

    #[test]
    fn a_sample_of_mold_leaves_the_patch_and_a_slip_bursts_it() {
        let mut w = world();
        w.spawn_structure(StructureKind::Chest, at(2, 1));
        w.molds.push(at(2, 1));
        assert_eq!(w.gatherable(), vec![Gather::Mold]);
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Gather(Gather::Mold)));
        assert!(said.contains("flat of the knife"), "{said}");
        assert_eq!(w.carried_count(ItemKind::GraveMold), 1);
        assert!(w.mold_at(at(2, 1)), "the patch is still there to burn");
        assert!(w.gatherable().is_empty(), "one sample to a patch");

        let mut w = world();
        w.molds.push(at(2, 1));
        dice(&mut w, (1, 2));
        let said = messages(&w.perform(Action::Gather(Gather::Mold)));
        assert!(said.contains("bursts"), "{said}");
        assert_eq!(w.carried_count(ItemKind::GraveMold), 0);
        assert!(!w.mold_at(at(2, 1)));
    }

    #[test]
    fn herbs_grow_at_the_edge_of_the_bog_and_a_stretch_is_picked_once() {
        let mut w = World::new_practice(
            5,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        w.no_wandering = true;
        let here = w.player().pos;
        assert_eq!(here.level, SURFACE);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx, dy) != (0, 0)
                    && matches!(
                        w.levels[SURFACE].tile(here.x + dx, here.y + dy),
                        Tile::Bog { .. }
                    )
                {
                    w.levels[SURFACE].set_tile(here.x + dx, here.y + dy, Tile::Path);
                }
            }
        }
        assert!(!w.gatherable().contains(&Gather::Herbs));
        w.levels[SURFACE].set_tile(here.x + 1, here.y, Tile::Bog { variant: 0 });
        assert!(w.gatherable().contains(&Gather::Herbs));
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Gather(Gather::Herbs)));
        assert!(said.contains("grey-leaved herb"), "{said}");
        assert_eq!(w.carried_count(ItemKind::BogHerbs), 1);
        assert!(!w.gatherable().contains(&Gather::Herbs));
    }

    #[test]
    fn a_batch_in_the_field_wants_a_flame_and_two_hundred_turns() {
        let mut w = world();
        stock(&mut w, ItemKind::BogHerbs, 2);
        snuff(&mut w);
        let said = messages(&w.perform(Action::Make(RecipeId::HealingDraught)));
        assert!(said.contains("wants a flame"), "{said}");
        assert_eq!(
            w.carried_count(ItemKind::BogHerbs),
            2,
            "nothing is used yet"
        );

        light_up(&mut w);
        let turn = w.turn();
        let said = make(&mut w, RecipeId::HealingDraught, (5, 5));
        assert!(
            said.contains("It comes out right: healing draughts."),
            "{said}"
        );
        assert_eq!(w.turn() - turn, 200);
        assert_eq!(w.carried_count(ItemKind::BogHerbs), 0);
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 2);
        assert!(w.brewing().batch.is_none());
    }

    #[test]
    fn a_failed_batch_is_wasted_and_a_pair_of_sixes_makes_one_more() {
        let mut w = world();
        stock(&mut w, ItemKind::BogHerbs, 4);
        let said = make(&mut w, RecipeId::HealingDraught, (1, 2));
        assert!(said.contains("is wasted"), "{said}");
        assert_eq!(w.carried_count(ItemKind::BogHerbs), 2);
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 0);

        light_up(&mut w);
        let said = make(&mut w, RecipeId::HealingDraught, (6, 6));
        assert!(said.contains("enough over for one more"), "{said}");
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 3);
    }

    #[test]
    fn a_fumble_does_what_the_recipe_says() {
        // Distilling poisons the maker.
        let mut w = world();
        stock(&mut w, ItemKind::SpiderGland, 2);
        stock(&mut w, ItemKind::GraveMold, 1);
        let said = make(&mut w, RecipeId::StrongVenom, (1, 1));
        assert!(said.contains("split in your thumb"), "{said}");
        assert!(w.player().health.poison.is_some_and(|p| p.strong));
        assert_eq!(w.carried_count(ItemKind::StrongVenom), 0);

        // A fire pot goes up in the hands.
        let mut w = world();
        for kind in [
            ItemKind::OilFlask,
            ItemKind::SmallPot,
            ItemKind::BurialCloth,
        ] {
            stock(&mut w, kind, 1);
        }
        let said = make(&mut w, RecipeId::FirePot, (1, 1));
        assert!(said.contains("takes light"), "{said}");
        assert_eq!(w.player().health.wounds.len(), 1);

        // Sleep dust takes its maker.
        let mut w = world();
        stock(&mut w, ItemKind::GraveMold, 1);
        stock(&mut w, ItemKind::BogHerbs, 2);
        let said = make(&mut w, RecipeId::SleepDust, (1, 1));
        assert!(said.contains("you sleep where you fall"), "{said}");
        assert!(w.player().health.paralysed + 1 >= recipes().asleep_turns);

        // What was in the jar gets out.
        let mut w = world();
        stock(&mut w, ItemKind::OrganJar, 1);
        stock(&mut w, ItemKind::Salt, 1);
        let said = make(&mut w, RecipeId::GhostSalt, (1, 1));
        assert!(said.contains("jar cracks"), "{said}");
        assert!(w
            .actors()
            .any(|(_, a)| a.kind == ActorKind::UrnSwarm && a.alive));
    }

    #[test]
    fn a_batch_left_is_taken_up_again_on_the_spot_and_lost_elsewhere() {
        let mut w = world();
        stock(&mut w, ItemKind::BogHerbs, 4);
        w.perform(Action::Make(RecipeId::HealingDraught));
        for _ in 0..50 {
            w.perform(Action::Continue);
        }
        w.perform(Action::Stop);
        let batch = w.brewing().batch.expect("it keeps");
        assert!(batch.done >= 50 && batch.done < 200);
        assert_eq!(
            w.carried_count(ItemKind::BogHerbs),
            2,
            "the herbs are in the pot"
        );
        let row = w
            .making_rows()
            .into_iter()
            .find(|r| r.act == Action::Make(RecipeId::HealingDraught))
            .unwrap();
        assert!(row.label.starts_with("Go on with"), "{}", row.label);

        let turn = w.turn();
        let said = make(&mut w, RecipeId::HealingDraught, (5, 5));
        assert!(said.contains("again"), "{said}");
        assert_eq!(w.turn() - turn, (200 - batch.done) as u64);
        assert_eq!(w.carried_count(ItemKind::BogHerbs), 2);
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 2);

        // Walk away from one and start another: the first is gone.
        w.perform(Action::Make(RecipeId::HealingDraught));
        w.perform(Action::Stop);
        assert_eq!(w.carried_count(ItemKind::BogHerbs), 0);
        w.player_mut().pos = at(4, 2);
        w.refresh_sight();
        stock(&mut w, ItemKind::BurialCloth, 2);
        let said = make(&mut w, RecipeId::Bandages, (5, 5));
        assert!(said.contains("past saving"), "{said}");
        assert!(w.brewing().batch.is_none());
    }

    #[test]
    fn work_for_the_hands_wants_no_fire() {
        let mut w = world();
        snuff(&mut w);
        // Lit by nothing: the check is made in the dark, and the dice
        // are good enough for it.
        stock(&mut w, ItemKind::Plank, 2);
        stock(&mut w, ItemKind::BurialCloth, 2);
        stock(&mut w, ItemKind::OilFlask, 1);
        let before = w.carried_count(ItemKind::Torch);
        let turn = w.turn();
        let said = make(&mut w, RecipeId::Torches, (6, 5));
        assert!(said.contains("It comes out right"), "{said}");
        assert_eq!(w.turn() - turn, 40);
        let lying = w
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::Torch && matches!(i.location, ItemLocation::Ground(_)))
            .count() as u32;
        assert_eq!(w.carried_count(ItemKind::Torch) + lying, before + 6);
    }

    #[test]
    fn an_alarm_line_takes_the_cheapest_trinket_in_the_pack() {
        let mut w = world();
        stock(&mut w, ItemKind::BurialCloth, 1);
        assert!(w.recipe_wants(RecipeId::AlarmLine).is_some());
        let gold = w
            .hand(
                Find {
                    make: Some(crate::entity::Make::Gold),
                    ..Find::plain(ItemKind::Ring)
                },
                &mut Vec::new(),
            )
            .unwrap();
        stock(&mut w, ItemKind::Brooch, 1);
        assert!(w.recipe_wants(RecipeId::AlarmLine).is_none());
        make(&mut w, RecipeId::AlarmLine, (6, 5));
        assert_eq!(w.carried_count(ItemKind::AlarmLine), 1);
        assert_eq!(w.carried_count(ItemKind::Brooch), 0);
        assert_ne!(w.item(gold).location, ItemLocation::Gone);
    }

    #[test]
    fn at_camp_a_batch_takes_the_evening_and_no_flame() {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        w.start_at_camp(30);
        assert!(w.at_camp());
        stock(&mut w, ItemKind::BogHerbs, 2);
        assert!(w.carried_light().is_none());
        let turn = w.turn();
        dice(&mut w, (5, 5));
        let said = messages(&w.perform(Action::Make(RecipeId::HealingDraught)));
        assert!(said.contains("give the evening"), "{said}");
        assert!(said.contains("It comes out right"), "{said}");
        assert!(w.turn() - turn >= recipes().camp_turns as u64);
        assert!(w.task().is_none());
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 2);
    }

    #[test]
    fn a_draught_takes_a_wound_point_off_and_stops_the_dying() {
        let mut w = world();
        stock(&mut w, ItemKind::HealingDraught, 3);
        let draught = |w: &World| w.best_tool(ItemKind::HealingDraught).unwrap().0;
        let said = messages(&w.perform(Action::UseItem(draught(&w))));
        assert!(said.contains("no wound"), "{said}");
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 3);

        // The bleeding wound first: serious to light, and it stops.
        let mut events = Vec::new();
        w.add_wound(Location::Legs, Severity::Light, &mut events);
        w.add_wound(Location::Body, Severity::Serious, &mut events);
        assert!(w.player().health.is_bleeding());
        let first = w.recovery[0].unwrap();
        let injured = w.time();
        w.perform(Action::Wait);
        let later = first + (w.time() - injured);
        let said = messages(&w.perform(Action::UseItem(draught(&w))));
        assert!(said.contains("the bleeding stops"), "{said}");
        assert!(!w.player().health.is_bleeding());
        assert_eq!(w.player().health.wound_points(), 2);
        assert_eq!(w.recovery, [Some(first), Some(later)]);
        // Then a light one goes altogether.
        w.perform(Action::UseItem(draught(&w)));
        assert_eq!(w.player().health.wounds.len(), 1);
        assert_eq!(w.recovery, [Some(later)]);

        // And it stops the dying.
        w.player_mut().health.dying = Some(20);
        let said = messages(&w.perform(Action::UseItem(draught(&w))));
        assert!(said.contains("You will live"), "{said}");
        assert!(!w.player().health.is_down());
        assert!(w.player().health.stabilised);
        assert_eq!(w.carried_count(ItemKind::HealingDraught), 0);
    }

    #[test]
    fn spirits_ease_dread_once_a_day_and_dull_the_wits_a_while() {
        let mut w = world();
        stock(&mut w, ItemKind::FlaskOfSpirits, 2);
        w.player_mut().dread = 3;
        let flask = |w: &World| w.best_tool(ItemKind::FlaskOfSpirits).unwrap().0;
        w.perform(Action::UseItem(flask(&w)));
        assert_eq!(w.player().dread, 3 - recipes().spirits_dread);
        let dulled = |w: &World, skill| {
            check::standing_modifiers(&w.player().character, skill)
                .iter()
                .any(|m| m.label == "the drink")
        };
        assert!(dulled(&w, Skill::Detection));
        assert!(!dulled(&w, Skill::Might));
        // A second flask the same day does nothing, and is not drunk.
        let said = messages(&w.perform(Action::UseItem(flask(&w))));
        assert!(said.contains("had today's"), "{said}");
        assert_eq!(w.carried_count(ItemKind::FlaskOfSpirits), 1);
        // It wears off.
        w.player_mut().dread = 0;
        for _ in 0..recipes().spirits_turns + 1 {
            w.perform(Action::Wait);
        }
        assert!(!dulled(&w, Skill::Detection));
    }

    #[test]
    fn bright_oil_makes_a_lamp_reach_further_until_plain_oil_goes_in() {
        let mut w = world();
        stock(&mut w, ItemKind::BrightOil, 1);
        let oil = w.best_tool(ItemKind::BrightOil).unwrap().0;
        let said = messages(&w.perform(Action::UseItem(oil)));
        assert!(said.contains("no lamp"), "{said}");
        stock(&mut w, ItemKind::OilLamp, 1);
        let lamp = w.best_tool(ItemKind::OilLamp).unwrap().0;
        let plain = w.flame_radius(lamp).unwrap();
        w.perform(Action::UseItem(oil));
        assert_eq!(w.carried_count(ItemKind::BrightOil), 0);
        assert_eq!(w.flame_radius(lamp), Some(plain + recipes().bright_radius));
        assert_eq!(w.item(lamp).fuel, ItemKind::OilLamp.burn_turns());
        // Burnt dry and filled from a plain flask, it is a plain lamp.
        w.items[lamp.0 as usize].fuel = 0;
        stock(&mut w, ItemKind::OilFlask, 1);
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Item(lamp),
            crate::world::Interaction::Refill,
        ));
        assert_eq!(w.flame_radius(lamp), Some(plain));
    }

    #[test]
    fn a_coffin_pried_open_leaves_a_plank() {
        let mut w = world();
        let coffin = w.spawn_structure(StructureKind::Coffin, at(2, 1));
        let planks = |w: &World| {
            w.items
                .iter()
                .filter(|i| i.kind == ItemKind::Plank && i.location != ItemLocation::Gone)
                .count()
        };
        assert_eq!(planks(&w), 0);
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Structure(coffin),
            crate::world::Interaction::Open,
        ));
        assert_eq!(w.structure(coffin).state, OpenState::Open);
        assert_eq!(planks(&w), 1);
    }

    fn foe(w: &mut World, kind: ActorKind, x: i32, y: i32) -> ActorId {
        let id = w.spawn_actor(kind, at(x, y)).expect("a free tile");
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = State::Hunting;
        a.revealed = true;
        a.met = true;
        // It stands where it is put until the test is done with it.
        a.next_time = u64::MAX / 2;
        w.refresh_sight();
        id
    }

    fn one(w: &mut World, kind: ItemKind) -> ItemId {
        stock(w, kind, 1);
        w.best_tool(kind).unwrap().0
    }

    #[test]
    fn a_fire_pot_burns_three_tiles_across_for_thirty_turns() {
        let mut w = world();
        let walker = foe(&mut w, ActorKind::BoneWalker, 5, 1);
        w.molds.push(at(6, 2));
        let pot = one(&mut w, ItemKind::FirePot);
        dice(&mut w, (5, 5));
        let said = messages(&w.perform(Action::UseItem(pot)));
        assert!(said.contains("sheet of fire"), "{said}");
        assert!(said.contains("mold there blackens"), "{said}");
        assert_eq!(w.carried_count(ItemKind::FirePot), 0);
        assert_eq!(w.fires().len(), 1);
        assert_eq!(w.fires()[0].pos, at(5, 1));
        assert!(w.burning(at(4, 2)) && w.burning(at(6, 2)) && !w.burning(at(3, 1)));
        assert!(!w.mold_at(at(6, 2)));
        // What stands in it burns, turn on turn, until it falls.
        for _ in 0..12 {
            w.perform(Action::Wait);
        }
        assert!(
            !w.actor(walker).alive,
            "{} hits",
            w.actor(walker).hits_taken
        );
        // Vermin will not go into it; the mindless dead will.
        let rats = foe(&mut w, ActorKind::RatPack, 8, 1);
        let dead = foe(&mut w, ActorKind::Shambler, 8, 3);
        assert!(w.barred(rats, at(6, 1)));
        assert!(!w.barred(dead, at(6, 2)));
        for _ in 0..25 {
            w.perform(Action::Wait);
        }
        assert!(w.fires().is_empty());
        assert!(!w.barred(rats, at(6, 1)));
    }

    #[test]
    fn a_pot_beside_a_sarcophagus_counts_as_one_fire() {
        let mut w = world();
        w.spawn_structure(StructureKind::Sarcophagus, at(5, 3));
        w.land_firepot(at(5, 2), &mut vec![]);
        assert!(w.burning(at(5, 2)) && !w.burning(at(5, 3)));
        assert!(w.making_line().contains("fires 1 "));
        w.ignite_at(at(1, 3), 5, &mut vec![]);
        assert!(w.making_line().contains("fires 2 "));
        w.extinguish_at(at(1, 3));
        assert!(w.making_line().contains("fires 1 "));
    }

    #[test]
    fn a_bad_throw_lands_beside_and_a_near_miss_still_lands() {
        let mut w = world();
        foe(&mut w, ActorKind::BoneWalker, 5, 2);
        let pot = one(&mut w, ItemKind::FirePot);
        dice(&mut w, (1, 1));
        let said = messages(&w.perform(Action::UseItem(pot)));
        assert!(said.contains("wide of"), "{said}");
        let landed = w.fires()[0].pos;
        assert_eq!(landed.distance(at(5, 2)), 1);

        // With nothing to throw at there is no throw.
        let mut far = world();
        let pot = one(&mut far, ItemKind::FirePot);
        let said = messages(&far.perform(Action::UseItem(pot)));
        assert!(said.contains("nothing within"), "{said}");
        assert_eq!(far.carried_count(ItemKind::FirePot), 1);
    }

    #[test]
    fn smoke_stops_sight_and_chokes_the_living() {
        let mut w = world();
        let rats = foe(&mut w, ActorKind::RatPack, 5, 1);
        let dead = foe(&mut w, ActorKind::BoneWalker, 8, 1);
        assert!(w.creature_sees_player(dead));
        let pot = one(&mut w, ItemKind::SmokePot);
        dice(&mut w, (5, 5));
        let said = messages(&w.perform(Action::UseItem(pot)));
        assert!(said.contains("smoke rolls out"), "{said}");
        assert!(w.smoky(at(5, 1)) && w.smoky(at(6, 2)) && !w.smoky(at(7, 1)));
        // The dead beyond it cannot see through, and the looter cannot
        // see them.
        assert!(!w.creature_sees_player(dead));
        assert!(!w.is_visible(at(8, 1)));
        // The living in it cough; the dead in it do not.
        assert!(w.choking(rats));
        w.actors[dead.0 as usize].pos = at(6, 2);
        assert!(!w.choking(dead));
        for _ in 0..21 {
            w.perform(Action::Wait);
        }
        assert!(w.smokes().is_empty());
        assert!(w.is_visible(at(8, 1)));
    }

    #[test]
    fn sleep_dust_takes_the_living_and_is_nothing_to_the_dead() {
        let mut w = world();
        foe(&mut w, ActorKind::BoneWalker, 3, 1);
        let dust = one(&mut w, ItemKind::SleepDust);
        let said = messages(&w.perform(Action::UseItem(dust)));
        assert!(said.contains("nothing living within"), "{said}");
        assert_eq!(w.carried_count(ItemKind::SleepDust), 1);

        let mut slept = 0;
        for seed in 0..30 {
            let mut w = world();
            let rats = foe(&mut w, ActorKind::RatPack, 3, 2);
            let dust = one(&mut w, ItemKind::SleepDust);
            w.play_rng = crate::rng::Rng::new(seed);
            w.perform(Action::UseItem(dust));
            assert_eq!(w.carried_count(ItemKind::SleepDust), 0);
            if w.actor(rats).mind.state == State::Dormant {
                slept += 1;
            }
        }
        assert!(slept > 5 && slept < 30, "{slept} of 30 slept");
    }

    #[test]
    fn ghost_salt_stops_a_spirit_at_a_line_and_tears_it_when_thrown() {
        let mut w = world();
        let salt = one(&mut w, ItemKind::GhostSalt);
        assert_eq!(w.item(salt).count, 3, "three measures");
        let shade = foe(&mut w, ActorKind::Wraith, 5, 1);
        let dead = foe(&mut w, ActorKind::BoneWalker, 5, 3);
        let said = messages(&w.perform(Action::LaySalt));
        assert!(said.contains("line of the grey salt"), "{said}");
        let here = w.player().pos;
        assert!(w.salted(here));
        assert!(w.barred(shade, here));
        assert!(!w.barred(dead, here));
        assert_eq!(w.item(salt).count, 2);
        assert!(messages(&w.perform(Action::LaySalt)).contains("already"));

        // Thrown, it is felt.
        let before = w.actor(shade).hits_taken;
        dice(&mut w, (6, 5));
        let said = messages(&w.perform(Action::UseItem(salt)));
        assert!(said.contains("like shot through smoke"), "{said}");
        assert!(w.actor(shade).hits_taken > before || !w.actor(shade).alive);
        assert_eq!(w.item(salt).count, 1);

        // The line goes dull in its time.
        w.brew.salt[0].until = w.turn() + 1;
        w.perform(Action::Wait);
        w.perform(Action::Wait);
        assert!(!w.salted(here));
    }

    #[test]
    fn ghost_salt_sends_a_whisperer_off_for_three_hundred_turns() {
        let mut w = world();
        let salt = one(&mut w, ItemKind::GhostSalt);
        let mut events = Vec::new();
        assert!(w.whisperer_comes(None, &mut events));
        assert!(w.whisperer().is_some());
        w.perform(Action::UseItem(salt));
        assert!(w.whisperer().is_none());
        assert_eq!(w.item(salt).count, 2);
        assert!(
            !w.whisperer_comes(None, &mut events),
            "not while the salt holds"
        );
        w.brew.salted_until = w.turn();
        assert!(w.whisperer_comes(None, &mut events));
    }

    #[test]
    fn venom_on_a_blade_bites_the_living_three_times_and_not_the_dead() {
        let mut w = world();
        let (blade, _) = w.wielded();
        let blade = blade.expect("a thief has a blade");
        let vial = one(&mut w, ItemKind::StrongVenom);
        let said = messages(&w.perform(Action::UseItem(vial)));
        assert!(said.contains("dull shine"), "{said}");
        assert_eq!(
            w.venom(),
            Some(Venom {
                item: blade,
                strong: true,
                doses: recipes().venom_doses
            })
        );
        let dead = foe(&mut w, ActorKind::Shambler, 2, 2);
        let mut events = Vec::new();
        assert_eq!(w.venom_bites(dead, Some(blade), &mut events), 0);
        assert_eq!(w.venom().unwrap().doses, 3);
        let rats = foe(&mut w, ActorKind::RatPack, 2, 1);
        assert_eq!(w.venom_bites(rats, None, &mut events), 0, "not with a fist");
        for left in [2, 1, 0] {
            assert_eq!(
                w.venom_bites(rats, Some(blade), &mut events),
                recipes().strong_venom_hits
            );
            assert_eq!(w.venom().map_or(0, |v| v.doses), left);
        }
        assert_eq!(w.venom_bites(rats, Some(blade), &mut events), 0);
        assert!(messages(&events).contains("the last of it"));
    }

    #[test]
    fn an_alarm_line_rings_once_for_what_walks_through_it() {
        let mut w = world();
        let line = one(&mut w, ItemKind::AlarmLine);
        w.player_mut().pos = at(4, 2);
        w.perform(Action::UseItem(line));
        assert_eq!(w.alarm_lines(), &[at(4, 2)]);
        assert_eq!(w.carried_count(ItemKind::AlarmLine), 0);
        w.player_mut().pos = at(1, 1);
        let dead = foe(&mut w, ActorKind::BoneWalker, 5, 2);
        let mut events = Vec::new();
        w.actors[dead.0 as usize].pos = at(4, 2);
        w.trip_line(dead, at(4, 2), &mut events);
        assert!(messages(&events).contains("alarm line rings"));
        assert!(w.alarm_lines().is_empty());
        // It lies where it was set, to be taken up and set again.
        assert!(
            w.items
                .iter()
                .any(|i| i.kind == ItemKind::AlarmLine
                    && i.location == ItemLocation::Ground(at(4, 2)))
        );
        events.clear();
        w.trip_line(dead, at(4, 2), &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn a_probing_pole_finds_more_traps_in_a_search() {
        let found = |pole: bool| {
            let mut n = 0;
            for seed in 0..60 {
                let mut w = world();
                if pole {
                    for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
                        if let Some(held) = w.player().equipment[slot.index()] {
                            if !w.item(held).lit {
                                w.destroy_item(held);
                            }
                        }
                    }
                    let id = one(&mut w, ItemKind::ProbingPole);
                    let free = [EquipSlot::MainHand, EquipSlot::OffHand]
                        .into_iter()
                        .find(|s| w.player().equipment[s.index()].is_none())
                        .expect("a free hand");
                    assert!(w.equip(id, free));
                }
                let trap = w.add_trap(crate::trap::TrapKind::Pit, at(2, 1), 3);
                w.play_rng = crate::rng::Rng::new(seed);
                w.perform(Action::Search);
                n += w.traps[trap].found as u32;
            }
            n
        };
        let (with, without) = (found(true), found(false));
        assert!(with > without, "{with} with a pole, {without} without");
    }

    #[test]
    fn the_witch_pays_full_value_for_ingredients_and_sells_none_of_them() {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        w.start_at_camp(30);
        stock(&mut w, ItemKind::BogHerbs, 1);
        let herbs = w.best_tool(ItemKind::BogHerbs).unwrap().0;
        let (bid, _) = w.bid(Trader::Witch, herbs).expect("she buys herbs");
        assert_eq!(bid, w.true_value(herbs));
        // What she takes at full worth is not for sale in camp, so it
        // cannot be bought to sell. Ghost salt is on her table, and the
        // bought ingredients on the outfitter's.
        let d = crate::data::data();
        for kind in &d.camp.witch_buys {
            assert!(d.camp.stock.iter().all(|r| r.item != *kind), "{kind:?}");
        }
        for (trader, item) in [
            (Trader::Witch, ItemKind::GhostSalt),
            (Trader::Outfitter, ItemKind::Salt),
            (Trader::Outfitter, ItemKind::Wax),
            (Trader::Outfitter, ItemKind::SmallPot),
        ] {
            assert!(d
                .camp
                .stock
                .iter()
                .any(|r| r.trader == trader && r.item == item));
        }
    }
}
