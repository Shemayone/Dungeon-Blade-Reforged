//! Brewing, distilling and crafting. Three skills turn what the barrows
//! hold into supplies: Witchcraft brews, Poisons distils, Crafting
//! builds. The recipes are rows of `data/recipes.ron`; this gathers what
//! goes into them, makes a batch at camp or beside a flame in the field,
//! and sees to what the simpler products do when used.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::loot::Find;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::task::{Job, Task};
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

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
}

impl RecipeId {
    pub const ALL: [RecipeId; 14] = [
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
const TRINKETS: [ItemKind; 3] = [ItemKind::Ring, ItemKind::Brooch, ItemKind::ArmRing];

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
    fn spend(&mut self, kind: ItemKind, mut n: u32) {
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
                    && match st.kind {
                        StructureKind::Sarcophagus | StructureKind::Coffin => {
                            st.state == OpenState::Open
                        }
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

    fn gather_check(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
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
    fn flame_beside(&self) -> bool {
        self.carried_light().is_some()
    }

    /// What a recipe still wants before a batch can be started, if
    /// anything.
    pub fn recipe_wants(&self, id: RecipeId) -> Option<String> {
        let def = id.def();
        let mut short: Vec<String> = def
            .needs
            .iter()
            .filter(|(kind, n)| self.carried_count(*kind) < *n)
            .map(|(kind, n)| format!("{n} {}", kind.name()))
            .collect();
        if def.trinket && self.trinket().is_none() {
            short.push("a ring, brooch or arm ring in the pack".to_string());
        }
        if !short.is_empty() {
            return Some(format!("You are short of {}.", short.join(", ")));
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
            for _ in 0..n + result.critical as u32 {
                self.hand(Find::plain(kind), events);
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
                self.last_harm = "A batch gone wrong".into();
                self.poison(false, events);
            }
            Fumble::Poisoned => {
                say(
                    events,
                    "The venom spits as it thickens, and some of it finds the split in your thumb.",
                );
                self.last_harm = "A batch gone wrong".into();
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
                self.last_harm = "A fire pot of your own making".into();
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
    fn use_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let d = recipes();
        let health = &self.player().health;
        Some(match self.item(id).kind {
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
            _ => return None,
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
            .filter(|i| self.item(*i).kind == ItemKind::OilLamp)
            .filter(|i| !(self.item(*i).bright && self.item(*i).fuel > 0))
            .collect();
        lamps.sort_by_key(|i| !matches!(self.item(*i).location, ItemLocation::Equipped(_)));
        lamps.first().copied()
    }

    /// How far a flame lights: its kind's reach, and more on bright oil.
    pub fn flame_radius(&self, id: ItemId) -> Option<i32> {
        let item = self.item(id);
        let radius = item.kind.light_radius()?;
        Some(if item.bright {
            radius + recipes().bright_radius
        } else {
            radius
        })
    }

    /// Drinks, swallows or pours out a carried thing.
    pub(crate) fn use_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        if !self.carried_items().contains(&id) {
            say(events, "You do not have that to hand.");
            return cost::FREE;
        }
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
        match self.item(id).kind {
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
                        health.wounds.remove(index);
                        say(
                            events,
                            format!(
                                "The draught is bitter and warm all the way down. The light wound to the {} closes as if a week had gone by.",
                                wound.location.name()
                            ),
                        );
                    }
                    Severity::Serious => {
                        health.wounds[index].severity = Severity::Light;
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
                item.fuel = ItemKind::OilLamp.burn_turns();
                item.bright = true;
                say(
                    events,
                    "You empty the lamp and fill it with the bright oil. It will burn whiter and reach further.",
                );
                self.refresh_sight();
                return cost::REFILL;
            }
            _ => return cost::FREE,
        }
        spent
    }

    /// What wears off with the turns.
    pub(crate) fn brew_turn(&mut self, events: &mut Vec<Event>) {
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
        for id in self.carried_items() {
            let kind = self.item(id).kind;
            if seen.contains(&kind) {
                continue;
            }
            if let Some((label, note, live)) = self.use_label(id) {
                seen.push(kind);
                rows.push(MakeRow {
                    label,
                    price: format!("have {}", self.carried_count(kind)),
                    note,
                    live,
                    act: Action::UseItem(id),
                });
            }
        }
        let camp = self.at_camp();
        for id in RecipeId::ALL {
            let def = id.def();
            let needs: Vec<String> = def
                .needs
                .iter()
                .map(|(kind, n)| {
                    format!("{n} {} (have {})", kind.name(), self.carried_count(*kind))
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
        rows
    }

    /// Hands the looter one bundle of a kind: for tests and the scripted
    /// run.
    pub fn give(&mut self, kind: ItemKind) -> bool {
        self.hand(Find::plain(kind), &mut Vec::new()).is_some()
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
            "carried: {}; batch: {}; tipsy: {}; working: {}",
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
            self.task.is_some()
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
    fn the_file_holds_every_recipe_and_nothing_is_made_of_nothing() {
        let d = recipes();
        assert_eq!(d.recipes.len(), RecipeId::ALL.len());
        for id in RecipeId::ALL {
            let def = id.def();
            assert!(!def.needs.is_empty(), "{id:?}");
            assert_eq!(RecipeId::from_id(&format!("{id:?}")), Some(id));
            // Brews and poisons want the fire; work for the hands does not.
            assert_eq!(
                def.fire,
                def.skill != Skill::Crafting || id == RecipeId::BrightOil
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
        let said = messages(&w.perform(Action::UseItem(draught(&w))));
        assert!(said.contains("the bleeding stops"), "{said}");
        assert!(!w.player().health.is_bleeding());
        assert_eq!(w.player().health.wound_points(), 2);
        // Then a light one goes altogether.
        w.perform(Action::UseItem(draught(&w)));
        assert_eq!(w.player().health.wounds.len(), 1);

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
