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
//! The numbers are in `data/provisions.ron`.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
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

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    pub fn larder(&self) -> &Larder {
        &self.larder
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

    /// Fed and watered by the camp, and the skins filled at its well.
    fn camp_table(&mut self) {
        let today = self.today();
        let full = rules().skin_drinks;
        for skin in self.skins() {
            self.items[skin.0 as usize].fuel = full;
        }
        if self.larder.ate == Some(today)
            && self.larder.drank == Some(today)
            && self.larder.hunger == 0
            && self.larder.thirst == 0
        {
            return;
        }
        self.larder.ate = Some(today);
        self.larder.drank = Some(today);
        self.larder.hunger = 0;
        self.larder.thirst = 0;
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
                self.dawn_after(reckoned, events);
            }
            reckoned += 1;
        }
        self.larder.reckoned = Some(today);
        if at_table {
            self.camp_table();
        }
        if dawned {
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
                    self.larder.drank = Some(day);
                    self.larder.thirst = 0;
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
        if self.larder.ate != Some(day) {
            match self
                .carried_items()
                .into_iter()
                .find(|i| self.item(*i).kind == ItemKind::Rations)
            {
                Some(ration) => {
                    self.use_up(ration);
                    self.larder.ate = Some(day);
                    self.larder.hunger = 0;
                    say(
                        events,
                        "You eat a ration from the pack as the day turns. It keeps the hunger off, and no more.",
                    );
                }
                None => {
                    self.larder.hunger = self.larder.hunger.saturating_add(1);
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
        self.larder.ate = Some(self.today());
        let was = self.larder.hunger;
        self.larder.hunger = 0;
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

    /// What the waterskin would do now: fill it where there is water and
    /// room in it, otherwise drink.
    pub(crate) fn skin_label(&self) -> (String, String, bool) {
        let r = rules();
        let skins = self.skins();
        let held = skins.iter().map(|s| self.item(*s).fuel).sum::<u32>();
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

    pub(crate) fn use_skin(&mut self, events: &mut Vec<Event>) -> u32 {
        let r = rules();
        let skins = self.skins();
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
        self.larder.drank = Some(self.today());
        let was = self.larder.thirst;
        self.larder.thirst = 0;
        self.feel_provisions();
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
        let pool = w.player().stamina_max();
        assert!(w.give(ItemKind::Rations));
        let ration = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Rations)
            .unwrap();
        w.perform(Action::UseItem(ration));
        assert_eq!(w.larder().hunger, 0);
        assert_eq!(w.player().stamina_max(), pool * 2);
        w.items[skin.0 as usize].fuel = drinks;
        let said = messages(&w.perform(Action::UseItem(skin)));
        assert!(said.contains("head clears"), "{said}");
        assert_eq!(thirsty(&w), 0);
        assert_eq!(w.item(skin).fuel, drinks - 1);
        // Drunk today: the skin is not drunk from again.
        let (_, note, live) = w.skin_label();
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
        let (label, _, live) = w.skin_label();
        assert_eq!(label, "Drink from the waterskin");
        assert!(!live);
        let at = w.player().pos;
        w.levels[at.level].set_tile(at.x + 1, at.y, Tile::Water { deep: false });
        let (label, _, live) = w.skin_label();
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
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(w.at_camp());
        w.perform(Action::Wait);
        assert_eq!((w.larder().hunger, w.larder().thirst), (0, 0));
        assert_eq!(water(&w), rules().skin_drinks);
        assert!(!w.player().health.hungry);
        assert_eq!(thirsty(&w), 0);
        // A night in camp is no hungrier.
        to_dawn(&mut w);
        assert_eq!((w.larder().hunger, w.larder().thirst), (0, 0));
        assert_eq!(water(&w), rules().skin_drinks);
    }

    #[test]
    fn the_numbers_load() {
        let r = rules();
        assert!(r.ration_stamina > 0 && r.skin_drinks >= 1);
        assert!(ProvisionRules::parse("(ration_stamina: 4)").is_err());
    }
}
