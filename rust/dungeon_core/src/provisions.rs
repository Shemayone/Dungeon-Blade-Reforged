//! Food and water. A day runs from dawn to dawn. In camp the looter eats
//! and drinks with everyone else; away from it, a ration and a drink
//! from the waterskin keep each day. At every dawn away from camp, what
//! was not eaten or drunk by choice is taken from the pack if it is
//! there, and a looter who has nothing goes hungry or thirsty.
//!
//! Hunger halves the stamina pool until a ration is eaten, and after a
//! few dawns each further one is a light wound. Thirst takes a point off
//! every check for each dawn, and sooner than hunger it wounds. A ration
//! eaten by choice, once a day, gives stamina back at once. A skin is
//! filled at any standing water, or at the camp's well.
//!
//! Mood tracks comfort separately from dread. Food, drink and rest each
//! count once per day, with credit for upgrading to a better grade.
//! Positive or negative spirits shift skill checks by a single flat step.
//! The numbers are in `data/provisions.ron`, the labels in `data/text/mood.ron`.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::camp::{Fare, Lodging, Revel};
use crate::entity::{ItemId, ItemKind};
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

/// The numbers of `data/provisions.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProvisionRules {
    pub ration_stamina: i32,
    pub skin_drinks: u32,
    pub starve_after: u8,
    pub parch_after: u8,
    pub most_thirst: u8,
    pub eat_turns: u32,
    pub drink_turns: u32,
    pub fill_turns: u32,
    pub(crate) mood: MoodRules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Grade {
    Poor,
    Plain,
    Good,
    Fine,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MoodRules {
    limit: i8,
    pub(crate) strong: i8,
    check_step: i8,
    hunger: i8,
    thirst: i8,
    grades: [i8; 4],
    ration: Grade,
    water: Grade,
    table: Grade,
    poor_meal: Grade,
    hot_meal: Grade,
    fine_meal: Grade,
    feast: Grade,
    spirits: Grade,
    ale: Grade,
    fine_ale: Grade,
    excess: Grade,
    song: Grade,
    bath: Grade,
    fire: Grade,
    bed: Grade,
    room: Grade,
}

#[derive(Deserialize)]
pub(crate) struct MoodText {
    labels: [String; 5],
    pub modifier: String,
    meal: String,
}

pub(crate) fn mood_text() -> &'static MoodText {
    static TEXT: OnceLock<MoodText> = OnceLock::new();
    TEXT.get_or_init(|| {
        ron::from_str(include_str!("../../../data/text/mood.ron")).expect("data/text/mood.ron")
    })
}

impl ProvisionRules {
    pub fn parse(source: &str) -> Result<ProvisionRules, String> {
        let data: ProvisionRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/provisions.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if data.skin_drinks == 0 || data.most_thirst == 0 {
            return Err("data/provisions.ron: a skin holds a drink, and thirst is felt".into());
        }
        let m = &data.mood;
        if m.strong < 2
            || m.strong > m.limit
            || m.check_step < 1
            || m.hunger < 1
            || m.thirst < 1
            || m.grades[Grade::Plain as usize] != 0
            || m.grades.windows(2).any(|g| g[0] >= g[1])
        {
            return Err("data/provisions.ron: check mood thresholds, losses and grades".into());
        }
        Ok(data)
    }
}

static RULES: OnceLock<ProvisionRules> = OnceLock::new();

/// The numbers, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn rules() -> &'static ProvisionRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/provisions.ron");
        let built_in = include_str!("../../../data/provisions.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => ProvisionRules::parse(&source),
                Err(e) => Err(format!("data/provisions.ron: {e}")),
            }
        } else {
            ProvisionRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// What the looter has eaten and drunk, and how long they have gone
/// without.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Larder {
    /// The last day on which the looter ate, and drank.
    pub ate: Option<u64>,
    pub drank: Option<u64>,
    /// Dawns gone by without food, and without water.
    pub hunger: u8,
    pub thirst: u8,
    /// The day whose dawn was last reckoned; none before the first turn.
    pub reckoned: Option<u64>,
    /// On the trail between camp and field: the camp's table is not
    /// there to eat at, wherever the looter is set down.
    pub on_trail: bool,
}

enum Comfort {
    Food,
    Drink,
    Rest,
}

/// Keep the best fare in each category for one day. Paying for the
/// same thing twice or taking a second helping grants nothing extra.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Comforts {
    day: u64,
    best: [Option<i8>; 3],
}

impl Comforts {
    /// Return today's improvement for this category. The counter previews
    /// an order on a copy of these three grades, leaving the world alone.
    fn credit(&mut self, day: u64, kind: Comfort, grade: Grade) -> i8 {
        let score = rules().mood.grades[grade as usize];
        if score == 0 {
            return 0;
        }
        if self.day != day {
            *self = Self {
                day,
                ..Default::default()
            };
        }
        let best = &mut self.best[kind as usize];
        if best.is_some_and(|old| score <= old) {
            return 0;
        }
        score.saturating_sub(best.replace(score).unwrap_or(0))
    }
}

fn check_adjustment(score: i8) -> i8 {
    score.signum() * rules().mood.check_step
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    /// Spirits are distinct from dread. The score travels with the looter.
    pub fn mood(&self) -> i8 {
        self.meetings.mood
    }

    pub fn mood_label(&self) -> &'static str {
        let strong = rules().mood.strong;
        let index = match self.mood() {
            n if n <= -strong => 0,
            n if n < 0 => 1,
            0 => 2,
            n if n < strong => 3,
            _ => 4,
        };
        &mood_text().labels[index]
    }

    /// Keep a single source of saved mood. Give the same modifier to
    /// check previews, ordinary rolls and opposed checks.
    pub(crate) fn refresh_mood(&mut self) {
        let adjustment = check_adjustment(self.mood());
        self.player_mut().character.set_mood_check(adjustment);
        self.refresh_blade_hunger();
        self.refresh_cold();
    }

    fn mood_after(&self, by: i8) -> i8 {
        let limit = rules().mood.limit;
        self.mood().saturating_add(by).clamp(-limit, limit)
    }

    pub(crate) fn change_mood(&mut self, by: i8) {
        self.meetings.mood = self.mood_after(by);
        self.refresh_mood();
    }

    fn enjoy(&mut self, day: u64, kind: Comfort, grade: Grade) {
        let gain = self.meetings.comforts.credit(day, kind, grade);
        self.change_mood(gain);
    }

    pub(crate) fn meal_note(&self, fare: Fare, dread: i32) -> String {
        let m = &rules().mood;
        let grade = match fare {
            Fare::Broth => m.poor_meal,
            Fare::HotMeal => m.hot_meal,
            Fare::Roast => m.fine_meal,
            _ => return String::new(),
        };
        let mut comforts = self.meetings.comforts.clone();
        let after = self.mood_after(comforts.credit(self.today(), Comfort::Food, grade));
        let old = self.player().dread;
        mood_text()
            .meal
            .replace("{before}", &format!("{:+}", self.mood()))
            .replace("{after}", &format!("{after:+}"))
            .replace("{modifier}", &format!("{:+}", check_adjustment(after)))
            .replace("{old}", &old.to_string())
            .replace("{new}", &(old - dread).max(0).to_string())
    }

    pub(crate) fn enjoy_poor_meal(&mut self) {
        self.enjoy(self.today(), Comfort::Food, rules().mood.poor_meal);
    }

    pub(crate) fn enjoy_meal(&mut self) {
        self.enjoy(self.today(), Comfort::Food, rules().mood.hot_meal);
    }

    pub(crate) fn enjoy_fine_meal(&mut self) {
        self.enjoy(self.today(), Comfort::Food, rules().mood.fine_meal);
    }

    pub(crate) fn enjoy_beer(&mut self) {
        self.enjoy(self.today(), Comfort::Drink, rules().mood.ale);
    }

    pub(crate) fn enjoy_spirits(&mut self) {
        self.enjoy(self.today(), Comfort::Drink, rules().mood.spirits);
    }

    pub(crate) fn enjoy_revel(&mut self, kind: Revel, amount: u32) {
        let m = &rules().mood;
        let camp = &crate::data::data().camp;
        let (kind, grade) = match kind {
            Revel::Feast => (Comfort::Food, m.feast),
            Revel::DrinkAndDice if amount > camp.sore_head => (Comfort::Drink, m.excess),
            Revel::DrinkAndDice if amount >= camp.carouse_from => (Comfort::Drink, m.fine_ale),
            Revel::DrinkAndDice => (Comfort::Drink, m.ale),
            Revel::BathHouse => (Comfort::Rest, m.bath),
            Revel::SongAndStory => (Comfort::Rest, m.song),
        };
        self.enjoy(self.today(), kind, grade);
    }

    pub(crate) fn enjoy_lodging(&mut self, kind: Lodging) {
        let m = &rules().mood;
        let grade = match kind {
            Lodging::Fire => m.fire,
            Lodging::Bed => m.bed,
            Lodging::Room => m.room,
        };
        self.enjoy(self.today(), Comfort::Rest, grade);
    }

    fn fed(&mut self, day: u64, food: Grade) {
        if self.larder.hunger > 0 {
            self.change_mood(rules().mood.hunger);
        }
        self.larder.hunger = 0;
        self.larder.ate = Some(day);
        self.enjoy(day, Comfort::Food, food);
    }

    fn watered(&mut self, day: u64, drink: Grade) {
        if self.larder.thirst > 0 {
            self.change_mood(rules().mood.thirst);
        }
        self.larder.thirst = 0;
        self.larder.drank = Some(day);
        self.enjoy(day, Comfort::Drink, drink);
    }

    pub fn larder(&self) -> &Larder {
        &self.larder
    }

    /// What comes with a night in the village alehouse.
    pub(crate) fn breakfast(&mut self) {
        let r = &rules().mood;
        self.fed(self.today(), r.ration);
        self.watered(self.today(), r.water);
        self.feel_provisions();
    }

    /// The day, counted in dawns since the game began.
    pub fn today(&self) -> u64 {
        self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
    }

    /// Waterskins on the looter, fullest first.
    fn skins(&self) -> Vec<ItemId> {
        let mut skins: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == ItemKind::Waterskin)
            .collect();
        skins.sort_by_key(|i| std::cmp::Reverse(self.item(*i).fuel));
        skins
    }

    /// Whether a drink would do the looter any good, or their skins.
    pub(crate) fn wants_water(&self) -> bool {
        self.larder.thirst > 0
            || self.larder.drank != Some(self.today())
            || self
                .skins()
                .iter()
                .any(|s| self.item(*s).fuel < rules().skin_drinks)
    }

    /// Fills every skin the looter carries.
    pub(crate) fn fill_skins(&mut self) {
        for skin in self.skins() {
            self.items[skin.0 as usize].fuel = rules().skin_drinks;
        }
    }

    /// Whether standing water lies underfoot or a step away.
    pub(crate) fn water_at_hand(&self) -> bool {
        let at = self.player().pos;
        let level = &self.levels[at.level];
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| {
                matches!(
                    level.tile(at.x + dx, at.y + dy),
                    Tile::Water { .. } | Tile::Bog { .. }
                )
            })
        })
    }

    /// The skins a use of this one draws on: it first, then the others
    /// carried. One lying on the ground is used alone.
    fn skins_from(&self, id: ItemId) -> Vec<ItemId> {
        let mut skins = self.skins();
        if !skins.contains(&id) {
            return vec![id];
        }
        skins.retain(|&s| s != id);
        skins.insert(0, id);
        skins
    }

    /// Hunger and thirst as the looter's body shows them: the halved
    /// pool, and the point off every check for each dawn of thirst.
    fn feel_provisions(&mut self) {
        let hungry = self.larder.hunger > 0;
        let thirst = self.larder.thirst.min(rules().most_thirst);
        let p = self.player_mut();
        p.health.hungry = hungry;
        p.character.set_thirst(thirst);
        p.stamina = p.stamina.min(p.stamina_max());
    }

    /// The common table keeps hunger and thirst off. Leave the skins
    /// alone so an empty one can be taken to the keeper or the well.
    fn camp_table(&mut self) {
        let today = self.today();
        if self.larder.ate == Some(today)
            && self.larder.drank == Some(today)
            && self.larder.hunger == 0
            && self.larder.thirst == 0
        {
            return;
        }
        self.fed(today, rules().mood.table);
        self.watered(today, rules().mood.table);
        self.feel_provisions();
    }

    /// Settles every dawn that has come since the last one settled. Runs
    /// after each turn, and after time skipped on the trail or asleep.
    pub(crate) fn provisions_turn(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        let today = self.today();
        // The first day was begun on a meal at camp.
        let Some(mut reckoned) = self.larder.reckoned else {
            self.larder.reckoned = Some(today);
            self.larder.ate = Some(today);
            self.larder.drank = Some(today);
            return;
        };
        let at_table = self.at_camp() && !self.larder.on_trail;
        let dawned = reckoned < today;
        while reckoned < today {
            if self.over.is_some() {
                return;
            }
            if !at_table {
                self.food_from_the_bags();
                self.dawn_after(reckoned, events);
            }
            reckoned += 1;
        }
        self.larder.reckoned = Some(today);
        if at_table {
            self.camp_table();
        }
        if dawned {
            self.meat_turns(events);
            self.forage_turns(events);
            self.dog_at_dawn(at_table, events);
            self.beasts_at_dawn(events);
            self.dawn_weather(events);
        }
    }

    /// The dawn that ends a day spent away from camp.
    fn dawn_after(&mut self, day: u64, events: &mut Vec<Event>) {
        let r = rules();
        if self.larder.drank != Some(day) {
            match self.skins().into_iter().find(|s| self.item(*s).fuel > 0) {
                Some(skin) => {
                    self.items[skin.0 as usize].fuel -= 1;
                    self.watered(day, r.mood.water);
                    let left = self.item(skin).fuel;
                    say(
                        events,
                        match left {
                            0 => "You drink the day's water from the skin, and that is the last of it.".to_string(),
                            1 => "You drink the day's water from the skin. There is one day's left.".to_string(),
                            n => format!("You drink the day's water from the skin. There is enough for {n} days more."),
                        },
                    );
                }
                None => {
                    self.larder.thirst = self.larder.thirst.saturating_add(1);
                    self.change_mood(-r.mood.thirst);
                    let t = self.larder.thirst;
                    say(
                        events,
                        if t == 1 {
                            "You wake dry-mouthed: there was nothing to drink yesterday. Thirst takes 1 off every check until you drink."
                                .to_string()
                        } else {
                            format!(
                                "A {} day without water. Your tongue is thick and your head pounds: {} off every check.",
                                ordinal(t),
                                t.min(r.most_thirst)
                            )
                        },
                    );
                }
            }
        }
        for roast in [ItemKind::RoastMeat, ItemKind::RoastFish] {
            if self.larder.ate != Some(day) && self.meat_at_dawn(roast, events) {
                self.fed(day, r.mood.hot_meal);
            }
        }
        let bread = self.carried_count(ItemKind::Rations) > 0;
        if self.larder.ate != Some(day) && !bread && self.forage_at_dawn(events) {
            self.fed(day, r.mood.ration);
        }
        for raw in [ItemKind::RawMeat, ItemKind::RawFish] {
            if self.larder.ate != Some(day) && !bread && self.meat_at_dawn(raw, events) {
                self.fed(day, r.mood.poor_meal);
            }
        }
        if self.larder.ate != Some(day) {
            match self
                .carried_items()
                .into_iter()
                .find(|i| self.item(*i).kind == ItemKind::Rations)
            {
                Some(ration) => {
                    self.use_up(ration);
                    self.fed(day, r.mood.ration);
                    say(
                        events,
                        "You eat a ration from the pack as the day turns. It keeps the hunger off, and no more.",
                    );
                }
                None => {
                    self.larder.hunger = self.larder.hunger.saturating_add(1);
                    self.change_mood(-r.mood.hunger);
                    let h = self.larder.hunger;
                    say(
                        events,
                        if h == 1 {
                            "You wake hungry: you ate nothing yesterday. Your stamina pool is halved until you eat."
                                .to_string()
                        } else {
                            format!(
                                "A {} day without food. You are weak with it; your stamina pool is halved until you eat.",
                                ordinal(h)
                            )
                        },
                    );
                }
            }
        }
        self.feel_provisions();
        if self.larder.thirst > r.parch_after {
            say(events, "Thirst: a light wound.");
            self.last_harm = "thirst".to_string();
            self.add_wound(Location::Body, Severity::Light, events);
        }
        if self.over.is_none() && self.larder.hunger > r.starve_after {
            say(events, "Hunger: a light wound.");
            self.last_harm = "hunger".to_string();
            self.add_wound(Location::Body, Severity::Light, events);
        }
    }

    /// What eating a ration would do now: the label, a note, and whether
    /// it can be done.
    pub(crate) fn ration_label(&self) -> (String, String, bool) {
        let r = rules();
        let label = "Eat a ration".to_string();
        if self.larder.ate == Some(self.today()) {
            let note = if self.at_camp() {
                "You eat at the camp's fire. Keep it for the field.".to_string()
            } else {
                "You have eaten today. Another would only weigh on you.".to_string()
            };
            return (label, note, false);
        }
        let note = if self.larder.hunger > 0 {
            format!(
                "Ends the hunger, and gives back {} stamina at once.",
                r.ration_stamina
            )
        } else {
            format!(
                "Gives back {} stamina at once, and keeps hunger off until the next dawn.",
                r.ration_stamina
            )
        };
        (label, note, true)
    }

    pub(crate) fn eat_ration(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let r = rules();
        self.use_up(id);
        let was = self.larder.hunger;
        self.fed(self.today(), r.mood.ration);
        self.feel_provisions();
        let p = self.player_mut();
        let before = p.stamina;
        p.stamina = (p.stamina + r.ration_stamina).min(p.stamina_max());
        let gained = p.stamina - before;
        say(
            events,
            if was > 0 {
                format!("You wolf the ration down. The weakness goes out of your arms ({gained} stamina).")
            } else {
                format!("You sit a moment and eat. Bread, hard cheese, a strip of smoked meat ({gained} stamina).")
            },
        );
        r.eat_turns * cost::STEP
    }

    /// What is said of a skin filled at this well, before and after.
    fn well_words(&self) -> (String, String) {
        if self.at_village_well() {
            return crate::village::words().well.clone();
        }
        let [before, after] = crate::text::text().camp.well.clone();
        (before, after)
    }

    pub(crate) fn has_eaten(&self) -> bool {
        self.larder.ate == Some(self.today())
    }

    /// A meal of what was hunted, raw or roast. Returns the stamina it
    /// gave back.
    pub(crate) fn meal_of_meat(&mut self, raw: bool) -> i32 {
        let r = rules();
        let grade = if raw {
            r.mood.poor_meal
        } else {
            r.mood.hot_meal
        };
        self.fed(self.today(), grade);
        self.feel_provisions();
        let p = self.player_mut();
        let before = p.stamina;
        if !raw {
            p.stamina = (p.stamina + r.ration_stamina).min(p.stamina_max());
        }
        p.stamina - before
    }

    /// A meal as good as a ration, of something else. Returns the stamina
    /// it gave back.
    pub(crate) fn plain_meal(&mut self) -> i32 {
        let r = rules();
        self.fed(self.today(), r.mood.ration);
        self.feel_provisions();
        let p = self.player_mut();
        let before = p.stamina;
        p.stamina = (p.stamina + r.ration_stamina).min(p.stamina_max());
        p.stamina - before
    }

    pub(crate) fn at_well(&self) -> bool {
        let here = self.player().pos;
        if self.at_village_well() {
            return true;
        }
        self.at_camp()
            && self.structures().any(|(_, s)| {
                !s.gone
                    && s.kind == crate::StructureKind::Prop(crate::Prop::Well)
                    && s.pos.is_adjacent(here)
            })
    }

    /// What the waterskin would do now: fill it where there is water and
    /// room in it, otherwise drink.
    pub(crate) fn skin_label(&self, id: ItemId) -> (String, String, bool) {
        let r = rules();
        let skins = self.skins_from(id);
        let held = skins.iter().map(|s| self.item(*s).fuel).sum::<u32>();
        if self.at_well() && skins.iter().any(|&s| self.item(s).fuel == 0) {
            return ("Fill the waterskin".into(), self.well_words().0, true);
        }
        let room = skins.iter().any(|s| self.item(*s).fuel < r.skin_drinks);
        if self.water_at_hand() && room && !self.at_camp() {
            return (
                "Fill the waterskin".to_string(),
                format!(
                    "From the standing water here, to {} days' water.",
                    r.skin_drinks
                ),
                true,
            );
        }
        let label = "Drink from the waterskin".to_string();
        if held == 0 {
            return (
                label,
                "It is empty. Fill it at standing water, or at the camp's well.".to_string(),
                false,
            );
        }
        if self.larder.drank == Some(self.today()) && self.larder.thirst == 0 {
            return (label, "You have had today's water.".to_string(), false);
        }
        let note = if self.larder.thirst > 0 {
            format!("Ends the thirst. {held} days' water left.")
        } else {
            format!("Keeps thirst off until the next dawn. {held} days' water left.")
        };
        (label, note, true)
    }

    /// A day's water, from whatever it was in.
    pub(crate) fn drink_water(&mut self) {
        self.watered(self.today(), rules().mood.water);
        self.feel_provisions();
    }

    pub(crate) fn use_skin(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let r = rules();
        let skins = self.skins_from(id);
        if self.at_well() {
            if let Some(&skin) = skins.iter().find(|&&id| self.item(id).fuel == 0) {
                self.items[skin.0 as usize].fuel = r.skin_drinks;
                let drawn = self.well_words().1;
                say(events, drawn);
                return r.fill_turns * cost::STEP;
            }
        }
        if self.water_at_hand() && !self.at_camp() {
            let mut filled = 0;
            for skin in &skins {
                let item = &mut self.items[skin.0 as usize];
                filled += r.skin_drinks - item.fuel.min(r.skin_drinks);
                item.fuel = r.skin_drinks;
            }
            if filled > 0 {
                let under = self.player().pos.level != crate::field::SURFACE;
                say(
                    events,
                    if under {
                        "You hold the skin under until it stops bubbling. The water is cold and tastes of stone."
                    } else {
                        "You fill the skin from the bog where the water stands clearest. It tastes of peat."
                    },
                );
                return r.fill_turns * cost::STEP;
            }
        }
        let Some(skin) = skins.into_iter().find(|s| self.item(*s).fuel > 0) else {
            return cost::FREE;
        };
        self.items[skin.0 as usize].fuel -= 1;
        let was = self.larder.thirst;
        self.drink_water();
        say(
            events,
            if was > 0 {
                "You drink until the skin is lighter by a day. Your head clears."
            } else {
                "You drink a day's water from the skin."
            },
        );
        r.drink_turns * cost::STEP
    }

    /// The trail: the camp's table is not there to eat at. Set around the
    /// time skipped walking it.
    pub(crate) fn set_on_trail(&mut self, on: bool) {
        self.larder.on_trail = on;
    }

    /// For the test scripts: "dawn" lets time pass to the next dawn,
    /// "empty" takes the rations and the water away, "water" opens a
    /// pool of standing water beside the looter.
    pub fn qa_provisions(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        match what {
            "dawn" => {
                let whole = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
                let turns = whole - crate::light::turn_of_day(self.turn());
                self.skip(turns, &mut events);
            }
            "empty" => {
                for id in self.carried_items() {
                    if self.item(id).kind == ItemKind::Rations {
                        self.destroy_item(id);
                    }
                }
                for skin in self.skins() {
                    self.items[skin.0 as usize].fuel = 0;
                }
            }
            "water" => {
                let at = self.player().pos;
                let spot = (-1..=1)
                    .flat_map(|dy| (-1..=1).map(move |dx| (at.x + dx, at.y + dy)))
                    .find(|&(x, y)| {
                        (x, y) != (at.x, at.y)
                            && self.levels[at.level].tile(x, y).is_walkable()
                            && self
                                .actor_at(crate::geom::GridPos::new(at.level, x, y))
                                .is_none()
                    });
                if let Some((x, y)) = spot {
                    self.levels[at.level].set_tile(x, y, Tile::Water { deep: false });
                }
            }
            _ => {}
        }
        events
    }

    /// A line for the test scripts.
    pub fn provisions_line(&self) -> String {
        let l = &self.larder;
        format!(
            "hunger {} thirst {} ate {} drank {} water {} rations {} pool {}",
            l.hunger,
            l.thirst,
            l.ate == Some(self.today()),
            l.drank == Some(self.today()),
            self.skins().iter().map(|s| self.item(*s).fuel).sum::<u32>(),
            self.carried_count(ItemKind::Rations),
            self.player().stamina_max(),
        )
    }
}

fn ordinal(n: u8) -> &'static str {
    match n {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        5 => "fifth",
        6 => "sixth",
        _ => "long",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::check;
    use crate::rules::Skill;

    const ROOM: &[&str] = &["##########", "#@.......#", "#........#", "##########"];

    fn world() -> World {
        let mut w = World::from_rows(ROOM, Background::Thief, 3);
        w.player_mut().dread = 0;
        // The first turn begins the reckoning, on the morning's meal.
        w.perform(Action::Wait);
        w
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

    /// Skips to the next dawn and settles it.
    fn to_dawn(w: &mut World) -> String {
        let whole = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        let turns = whole - crate::light::turn_of_day(w.turn());
        let mut events = Vec::new();
        w.skip(turns, &mut events);
        // Nothing in the room is to make these tests about dread.
        w.player_mut().dread = 0;
        messages(&events)
    }

    fn water(w: &World) -> u32 {
        w.skins().iter().map(|s| w.item(*s).fuel).sum()
    }

    fn thirsty(w: &World) -> i32 {
        check::standing_modifiers(&w.player().character, Skill::Detection)
            .iter()
            .filter(|m| m.label == "thirst")
            .map(|m| m.value)
            .sum()
    }

    fn empty_skins(w: &mut World) {
        for s in w.skins() {
            w.items[s.0 as usize].fuel = 0;
        }
    }

    #[test]
    fn every_looter_sets_out_with_a_ration_and_a_full_skin() {
        let w = world();
        assert_eq!(w.carried_count(ItemKind::Rations), 1);
        assert_eq!(water(&w), rules().skin_drinks);
        assert_eq!(w.larder().ate, Some(w.today()));
        assert_eq!(w.larder().drank, Some(w.today()));
    }

    #[test]
    fn a_dawn_takes_the_day_s_food_and_water_from_the_pack() {
        let mut w = world();
        let full_pool = w.player().stamina_max();
        // The first day began on the camp's meal: its dawn takes nothing.
        let said = to_dawn(&mut w);
        assert!(!said.contains("ration"), "{said}");
        assert_eq!(water(&w), rules().skin_drinks);
        // The second day nothing was eaten or drunk by choice.
        let said = to_dawn(&mut w);
        assert!(said.contains("You eat a ration"), "{said}");
        assert!(said.contains("You drink the day's water"), "{said}");
        assert_eq!(w.carried_count(ItemKind::Rations), 0);
        assert_eq!(water(&w), rules().skin_drinks - 1);
        assert_eq!(w.player().stamina_max(), full_pool);
        // No ration left: the next dawn is a hungry one, and halves the pool.
        let said = to_dawn(&mut w);
        assert!(said.contains("You wake hungry"), "{said}");
        assert_eq!(w.larder().hunger, 1);
        assert_eq!((w.mood(), w.player().character.mood_check()), (-1, -1));
        assert_eq!(w.player().stamina_max(), full_pool / 2);
        assert!(w.player().stamina <= full_pool / 2);
        assert_eq!(thirsty(&w), 0);
        // An empty skin: thirst, a point off every check for each dawn.
        empty_skins(&mut w);
        let said = to_dawn(&mut w);
        assert!(said.contains("dry-mouthed"), "{said}");
        assert_eq!(thirsty(&w), -1);
        to_dawn(&mut w);
        assert_eq!(thirsty(&w), -2);
    }

    #[test]
    fn a_ration_eaten_by_choice_gives_stamina_once_a_day() {
        let mut w = world();
        let ration = |w: &World| {
            w.carried_items()
                .into_iter()
                .find(|i| w.item(*i).kind == ItemKind::Rations)
        };
        // Today was eaten at camp.
        let (_, note, live) = w.ration_label();
        assert!(!live, "{note}");
        to_dawn(&mut w);
        assert!(w.give(ItemKind::Rations));
        w.player_mut().stamina = 2;
        let before = w.turn();
        let said = messages(&w.perform(Action::UseItem(ration(&w).unwrap())));
        assert!(said.contains("eat"), "{said}");
        assert_eq!(w.player().stamina, 2 + rules().ration_stamina);
        assert_eq!(w.turn() - before, rules().eat_turns as u64);
        assert_eq!(w.carried_count(ItemKind::Rations), 1);
        // A second one the same day is not eaten.
        let said = messages(&w.perform(Action::UseItem(ration(&w).unwrap())));
        assert!(said.contains("eaten today"), "{said}");
        assert_eq!(w.carried_count(ItemKind::Rations), 1);
        // And the dawn that ends the day takes none from the pack.
        to_dawn(&mut w);
        assert_eq!(w.carried_count(ItemKind::Rations), 1);
        assert_eq!(w.larder().hunger, 0);
    }

    #[test]
    fn eating_ends_hunger_and_drinking_ends_thirst() {
        let mut w = world();
        assert_eq!(w.mood(), 0);
        to_dawn(&mut w);
        let ration = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Rations)
            .unwrap();
        w.destroy_item(ration);
        let skin = w.skins()[0];
        let drinks = w.item(skin).fuel;
        w.items[skin.0 as usize].fuel = 0;
        to_dawn(&mut w);
        assert_eq!((w.larder().hunger, w.larder().thirst), (1, 1));
        assert_eq!(w.mood(), -3);
        let pool = w.player().stamina_max();
        assert!(w.give(ItemKind::Rations));
        let ration = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Rations)
            .unwrap();
        w.perform(Action::UseItem(ration));
        assert_eq!(w.larder().hunger, 0);
        assert_eq!(w.mood(), -2);
        assert_eq!(w.player().stamina_max(), pool * 2);
        w.items[skin.0 as usize].fuel = drinks;
        let said = messages(&w.perform(Action::UseItem(skin)));
        assert!(said.contains("head clears"), "{said}");
        assert_eq!(thirsty(&w), 0);
        assert_eq!(w.mood(), 0);
        assert_eq!(w.player().character.mood_check(), 0);
        assert_eq!(w.item(skin).fuel, drinks - 1);
        // Drunk today: the skin is not drunk from again.
        let (_, note, live) = w.skin_label(w.skins()[0]);
        assert!(!live, "{note}");
    }

    #[test]
    fn days_without_water_and_then_food_wound() {
        let mut w = world();
        let r = rules();
        to_dawn(&mut w);
        for id in w.carried_items() {
            if matches!(w.item(id).kind, ItemKind::Rations) {
                w.destroy_item(id);
            }
        }
        empty_skins(&mut w);
        let mut thirst_wound = None;
        let mut hunger_wound = None;
        for day in 1..=(r.starve_after as u32 + 1) {
            let said = to_dawn(&mut w);
            if said.contains("Thirst: a light wound") && thirst_wound.is_none() {
                thirst_wound = Some(day);
            }
            if said.contains("Hunger: a light wound") && hunger_wound.is_none() {
                hunger_wound = Some(day);
            }
            if w.over.is_some() {
                break;
            }
        }
        assert_eq!(thirst_wound, Some(r.parch_after as u32 + 1));
        assert_eq!(hunger_wound, Some(r.starve_after as u32 + 1));
        assert_eq!(thirsty(&w), -(r.most_thirst as i32));
    }

    #[test]
    fn a_skin_is_filled_at_standing_water() {
        let mut w = world();
        let skin = w.skins()[0];
        w.items[skin.0 as usize].fuel = 0;
        let (label, _, live) = w.skin_label(w.skins()[0]);
        assert_eq!(label, "Drink from the waterskin");
        assert!(!live);
        let at = w.player().pos;
        w.levels[at.level].set_tile(at.x + 1, at.y, Tile::Water { deep: false });
        let (label, _, live) = w.skin_label(w.skins()[0]);
        assert_eq!(label, "Fill the waterskin");
        assert!(live);
        let before = w.turn();
        w.perform(Action::UseItem(skin));
        assert_eq!(w.item(skin).fuel, rules().skin_drinks);
        assert_eq!(w.turn() - before, rules().fill_turns as u64);
        assert!(w.item(skin).display_name().contains("4 days' water"));
    }

    #[test]
    fn camp_feeds_and_fills_and_the_trail_does_not() {
        let mut w = World::new_practice(
            5,
            "Ysolde",
            crate::rules::Character::default(),
            Some(Background::Thief),
        );
        w.no_wandering = true;
        w.perform(Action::Wait);
        // Two days in the field on nothing: hungry and thirsty.
        for id in w.carried_items() {
            if w.item(id).kind == ItemKind::Rations {
                w.destroy_item(id);
            }
        }
        empty_skins(&mut w);
        to_dawn(&mut w);
        to_dawn(&mut w);
        assert!(w.larder().hunger > 0 && w.larder().thirst > 0);
        assert_eq!(w.mood(), -3);
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(w.at_camp());
        w.perform(Action::Wait);
        assert_eq!((w.larder().hunger, w.larder().thirst), (0, 0));
        assert_eq!(water(&w), 0, "returning leaves room for beer");
        let well = w
            .structures()
            .find(|(_, s)| s.kind == crate::StructureKind::Prop(crate::Prop::Well))
            .unwrap()
            .1
            .pos;
        w.player_mut().pos = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(x, y)| well.offset(x, y))
            .find(|&p| w.is_passable(p))
            .unwrap();
        w.refresh_sight();
        let skin = w.skins()[0];
        let purse = w.funds();
        let before = w.turn();
        w.perform(Action::UseItem(skin));
        assert_eq!(w.turn() - before, u64::from(rules().fill_turns));
        assert_eq!(w.funds(), purse);
        assert_eq!(water(&w), rules().skin_drinks);
        assert!(!w.player().health.hungry);
        assert_eq!(thirsty(&w), 0);
        // A night in camp is no hungrier.
        to_dawn(&mut w);
        assert_eq!(w.mood(), 0);
        assert_eq!((w.larder().hunger, w.larder().thirst), (0, 0));
        assert_eq!(water(&w), rules().skin_drinks);
    }

    #[test]
    fn the_best_meal_drink_and_rest_count_once_per_day_even_after_loading() {
        let mut w = world();
        let rolls = w.play_rng.clone();
        let neutral = w.mood_label();
        w.enjoy_meal();
        assert_eq!(w.mood(), 1);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        // The save and replay readers restore this derived value after
        // reading the world. The raw character stores no duplicate.
        assert_eq!(w.player().character.mood_check(), 0);
        w.refresh_mood();
        assert_eq!(w.player().character.mood_check(), 1);
        w.enjoy_meal();
        assert_eq!(w.mood(), 1);
        w.enjoy_revel(Revel::Feast, 0);
        w.enjoy_meal();
        assert_eq!(w.mood(), 2);
        w.enjoy_spirits();
        w.enjoy_revel(Revel::DrinkAndDice, 10);
        assert_eq!(w.mood(), 3);
        w.enjoy_revel(Revel::DrinkAndDice, crate::data::data().camp.carouse_from);
        assert_eq!(w.mood(), 4);
        assert_ne!(w.mood_label(), neutral);
        w.enjoy_lodging(Lodging::Room);
        assert_eq!(w.mood(), rules().mood.limit);
        assert_eq!(w.play_rng, rolls);
    }

    #[test]
    fn poor_fare_and_empty_days_lower_mood_but_the_penalty_is_bounded() {
        let mut w = world();
        let mut character = w.player().character.clone();
        let excess = crate::data::data().camp.sore_head + 1;
        w.enjoy_revel(Revel::DrinkAndDice, excess);
        assert_eq!(w.mood(), -1);
        character.set_mood_check(-1);
        assert_eq!(w.player().character, character);
        w.qa_provisions("empty");
        to_dawn(&mut w);
        to_dawn(&mut w);
        assert_eq!(w.mood(), -4);
        to_dawn(&mut w);
        assert_eq!(w.mood(), -rules().mood.limit);
        assert_eq!(w.player().character.mood_check(), -1);
        w.enjoy_meal();
        w.enjoy_meal();
        assert_eq!(w.mood(), -4);
        assert!(!w.mood_label().is_empty());
    }

    #[test]
    fn the_menu_predicts_only_the_improvement_and_never_takes_it() {
        let mut w = world();
        w.player_mut().dread = 2;
        let before = w.meetings.clone();
        assert_eq!(
            w.meal_note(Fare::Broth, 1),
            "Mood +0 → -1. Checks -1. Dread 2 → 1."
        );
        assert_eq!(
            w.meal_note(Fare::Roast, 3),
            "Mood +0 → +2. Checks +1. Dread 2 → 0."
        );
        assert_eq!(w.meetings, before);
        w.enjoy_meal();
        assert!(w.meal_note(Fare::HotMeal, 1).starts_with("Mood +1 → +1."));
        assert!(w.meal_note(Fare::Roast, 3).starts_with("Mood +1 → +2."));
        w.enjoy_fine_meal();
        assert_eq!(w.mood(), 2);
        w.enjoy_beer();
        w.enjoy_lodging(Lodging::Bed);
        to_dawn(&mut w);
        assert!(w.meal_note(Fare::Roast, 3).starts_with("Mood +4 → +5."));
        w.enjoy_fine_meal();
        assert_eq!(w.mood(), 5);
    }

    #[test]
    fn better_fare_changes_the_roll_and_its_preview_only_once() {
        let mut w = world();
        let roll = |w: &World| {
            check::resolve(
                &w.player().character,
                Skill::Might,
                check::Difficulty::Standard,
                vec![],
                (3, 4),
            )
        };
        let usual = roll(&w);
        let chance = w.force_chance();
        assert_eq!(w.player().character.mood_check(), 0);
        assert!(!usual.describe().contains("mood"));

        w.enjoy_poor_meal();
        w.enjoy_poor_meal();
        assert_eq!(w.mood(), -1);
        assert_eq!(roll(&w).total, usual.total - 1);
        assert!(roll(&w).describe().contains("mood -1"));
        assert!(w.force_chance() < chance);

        w.enjoy_meal();
        assert_eq!(w.mood(), 1);
        assert_eq!(roll(&w).total, usual.total + 1);
        assert!(w.force_chance() > chance);
        let better = w.force_chance();
        w.enjoy_fine_meal();
        w.enjoy_fine_meal();
        w.enjoy_poor_meal();
        assert_eq!(w.mood(), 2);
        w.enjoy_beer();
        w.enjoy_beer();
        assert_eq!(w.mood(), 3);
        assert_eq!(roll(&w).describe().matches("mood +1").count(), 1);
        assert_eq!(roll(&w).total, usual.total + 1);
        assert_eq!(w.force_chance(), better);
        let ch = w.player().character.clone();
        let opposed = check::check_against(&mut w.play_rng, &ch, Skill::Might, 9, vec![]);
        assert_eq!(opposed.describe().matches("mood +1").count(), 1);
    }

    #[test]
    fn the_numbers_load() {
        let r = rules();
        assert!(r.ration_stamina > 0 && r.skin_drinks >= 1);
        assert!(ProvisionRules::parse("(ration_stamina: 4)").is_err());
        let invalid = include_str!("../../../data/provisions.ron").replace("limit: 5", "limit: 0");
        assert!(ProvisionRules::parse(&invalid).is_err());
    }
}
