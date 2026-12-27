//! The looter's horses and mules. The smith at the village sells them
//! ([`StableDeal`]). They carry saddlebags, and a looter who does not weigh
//! them down too much: in the saddle a step costs a share of what it does
//! on foot, by the ground ([`World::ride_percent`]), and the map of the
//! country goes by the same share, so that a hexagon is as long on the map
//! as it is tile by tile.
//!
//! Like the dog (`dog.rs`) a beast is not a creature of the field: it takes
//! up no tile, walks in the looter's steps and waits at the mouth of
//! anything that goes down. Unlike the dog it is worth something. Left
//! alone up there it may be robbed, hurt or killed while the looter is
//! below; those rolls come from the seed and the hour, and nothing here
//! touches the play stream of a looter who owns no beast.
//!
//! Whatever wants two hands or a foot on the ground gets the looter down
//! first ([`World::beasts_before`]). The numbers are in `data/beasts.ron`,
//! the words in `data/text/beasts.ron`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::camp::{silver, Deal, Offer, Trader};
use crate::check::{self, Difficulty, Modifier};
use crate::combat::Family;
use crate::container::{Container, ContainerId};
use crate::country::{map, Hex};
use crate::entity::{ItemId, ItemKind, ItemLocation, StructureKind};
use crate::field::{stage_rng, SURFACE};
use crate::geom::GridPos;
use crate::menu::MenuLine;
use crate::noise::{cue, Sound};
use crate::rules::Skill;
use crate::world::{Event, Interaction, World};
use crate::wound::{Location, Severity};

/// Turns in an hour.
const HOUR: u64 = 360;
/// How far from the looter's place in a house room is looked for before it.
const OUTSIDE: i32 = 16;
/// Tiles from which a beast that follows comes up at a word.
const AT_A_WORD: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BeastKind {
    Horse,
    Mule,
}

impl BeastKind {
    pub const ALL: [Self; 2] = [Self::Horse, Self::Mule];

    fn def(self) -> &'static KindDef {
        &RULES.kinds[&self]
    }

    pub fn name(self) -> &'static str {
        &WORDS.kinds[&self]
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct KindDef {
    price: u32,
    bags: (u32, u32),
    carries: u32,
    wind: u16,
    picky: bool,
    steady: bool,
    seat: i32,
    pace: BTreeMap<String, u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Oats {
    days: u8,
    price: u32,
    most: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Alone {
    day: u32,
    night: u32,
    thieves: u32,
    takes: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    most: usize,
    kinds: BTreeMap<BeastKind, KindDef>,
    rider: u32,
    resale: u32,
    oats: Oats,
    breath: u64,
    blow: i32,
    shot: i32,
    struck: u32,
    lame: u64,
    shies: u32,
    calm: u64,
    bolts: i32,
    balks: u32,
    loud: i32,
    alone: Alone,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    names: BTreeMap<BeastKind, Vec<String>>,
    kinds: BTreeMap<BeastKind, String>,
    looks: BTreeMap<BeastKind, String>,
    lame_look: String,
    hungry_look: String,
    pub bags: String,
    load: String,
    oats_left: String,
    buy: String,
    buy_notes: BTreeMap<BeastKind, String>,
    bought: BTreeMap<BeastKind, String>,
    full: String,
    sell: String,
    sell_note: String,
    sell_loaded: String,
    sell_away: String,
    sold: String,
    oats: String,
    oats_note: String,
    oats_full: String,
    oats_bought: String,
    word: String,
    word_note: String,
    ride: String,
    down: String,
    tie: String,
    lead: String,
    lodge: String,
    fetch: String,
    unload: String,
    open: String,
    mounted: String,
    dismounted: String,
    tied: String,
    led: String,
    lodged: String,
    fetched: String,
    unloaded: String,
    unloaded_part: String,
    empty_bags: String,
    whistle: String,
    whistle_none: String,
    no_camp: String,
    no_lame: String,
    no_load: String,
    no_foe: String,
    no_far: String,
    no_state: String,
    refuses: String,
    comes_home: String,
    waits: String,
    collected: String,
    blown: String,
    no_gallop: String,
    balks: String,
    shies: String,
    throws: String,
    struck: String,
    riding: String,
    saddle: String,
    from_saddle: String,
    moving_seat: String,
    thief: String,
    thief_empty: String,
    wolves: String,
    killed: String,
    sound: String,
    ate_oats: String,
    hungry: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rules: Rules =
        ron::from_str(include_str!("../../../data/beasts.ron")).expect("data/beasts.ron");
    for kind in BeastKind::ALL {
        let def = rules.kinds.get(&kind).expect("data/beasts.ron: kinds");
        let grounds = def.pace.keys().map(String::as_str);
        let known: Vec<&str> = [
            "farmland",
            "hills",
            "marsh",
            "meadow",
            "moor",
            "mountains",
            "oaks",
            "pines",
            "road",
        ]
        .into();
        assert!(grounds.eq(known), "data/beasts.ron: pace of {kind:?}");
    }
    rules
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let source = crate::text::fill(include_str!("../../../data/text/beasts.ron"));
    ron::from_str(&source).expect("data/text/beasts.ron")
});

pub fn words() -> &'static Words {
    &WORDS
}

/// One of the looter's horses and mules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beast {
    pub kind: BeastKind,
    /// Its place among the names of its kind.
    name: u8,
    /// Where it is, on the ground in hand.
    at: Option<GridPos>,
    pub(crate) bags: ContainerId,
    /// It stands where it was left.
    tied: bool,
    /// It stays in the camp's lines when the looter goes.
    lodged: bool,
    /// Days of oats in its nosebag, and whether it went without.
    oats: u8,
    hungry: bool,
    /// The first day it is sound again.
    lame: u64,
    /// Steps it can still gallop, and the turn that was counted.
    wind: u16,
    breathed: u64,
}

/// Appended to the world: the looter's beasts and which one they ride.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stable {
    pub(crate) beasts: Vec<Beast>,
    riding: Option<u8>,
    /// The looter's last steps, the oldest first: the beasts walk in them.
    steps: Vec<GridPos>,
    /// How many there have been, for the names.
    had: u8,
    /// The hour up to which it is settled what happened to those who wait,
    /// while the looter is below.
    waiting: Option<u64>,
    /// What there is to find on coming up again.
    news: Vec<String>,
    /// The turn until which a horse stands the sight of the dead.
    calm: u64,
    /// They got down out on the map, and mean to walk.
    afoot: bool,
}

/// What a looter does with a beast, by its place among theirs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BeastAct {
    Ride(u8),
    Down,
    /// Leave it standing, or take its rope again.
    Tie(u8),
    Lead(u8),
    /// In camp: whether it comes along the next time.
    Lodge(u8),
    Fetch(u8),
    /// In camp: what is in the bags into the chest by the tent.
    Unload(u8),
    Whistle,
    /// Look into its bags.
    Bags(u8),
}

/// Business over horses and mules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StableDeal {
    Buy(BeastKind),
    Sell(u8),
    /// A nosebag for one of them, at the outfitter's.
    Oats(u8),
    /// The outfitter says where they are to be had.
    Word,
}

impl StableDeal {
    pub(crate) fn trader(self) -> Trader {
        match self {
            Self::Buy(_) | Self::Sell(_) => Trader::Farrier,
            Self::Oats(_) | Self::Word => Trader::Outfitter,
        }
    }
}

/// What the front end draws of a beast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    pub kind: BeastKind,
    pub at: GridPos,
    pub ridden: bool,
    /// It stands and has time to graze.
    pub tied: bool,
    pub loaded: bool,
    pub lame: bool,
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// What can be done from the saddle. Anything else gets the looter down.
fn in_saddle(action: Action) -> bool {
    match action {
        Action::Interact(_, how) => matches!(
            how,
            Interaction::Attack(_)
                | Interaction::Examine
                | Interaction::Talk
                | Interaction::Parley
                | Interaction::Read
        ),
        Action::Sneak(_)
        | Action::Search
        | Action::Treat
        | Action::Rest
        | Action::Chalk
        | Action::TakeStair
        | Action::Rite(..)
        | Action::Ritual(_)
        | Action::Study(_)
        | Action::StudySpell(..)
        | Action::Gather(_)
        | Action::Make(_)
        | Action::ReadTestament(_)
        | Action::SetSnare(_)
        | Action::LaySalt
        | Action::Mend(_)
        | Action::Dig(_)
        | Action::Liquid(_)
        | Action::Potion(_)
        | Action::Home(_)
        | Action::Scratch => false,
        _ => true,
    }
}

impl World {
    // ---- which and where ---------------------------------------------------

    /// The looter's beasts, in the order they came by them.
    pub fn beasts(&self) -> &[Beast] {
        &self.stable.beasts
    }

    pub fn beast_name(&self, i: usize) -> &'static str {
        let b = &self.stable.beasts[i];
        let names = &WORDS.names[&b.kind];
        &names[b.name as usize % names.len()]
    }

    fn named(&self, line: &str, i: usize) -> String {
        line.replace("{name}", self.beast_name(i))
    }

    /// The beast the looter is on.
    pub fn riding(&self) -> Option<usize> {
        self.stable.riding.map(usize::from)
    }

    pub fn beast_at(&self, i: usize) -> Option<GridPos> {
        self.stable.beasts.get(i)?.at
    }

    fn beast_lame(&self, i: usize) -> bool {
        self.stable.beasts[i].lame > self.today()
    }

    /// Whether a beast goes where the looter goes.
    fn comes_along(&self, i: usize) -> bool {
        !self.stable.beasts[i].lodged
    }

    /// Everything there is to draw.
    pub fn beasts_seen(&self) -> Vec<Seen> {
        (0..self.stable.beasts.len())
            .filter_map(|i| {
                let b = &self.stable.beasts[i];
                Some(Seen {
                    kind: b.kind,
                    at: b.at?,
                    ridden: self.riding() == Some(i),
                    tied: b.tied || b.lodged || self.at_camp(),
                    loaded: !self.container(b.bags).items().is_empty(),
                    lame: self.beast_lame(i),
                })
            })
            .collect()
    }

    /// What there is to see of one, with what it carries.
    pub fn beast_look(&self, i: usize) -> String {
        let b = &self.stable.beasts[i];
        let mut parts = vec![self.named(&WORDS.looks[&b.kind], i)];
        if self.beast_lame(i) {
            parts.push(self.named(&WORDS.lame_look, i));
        }
        if b.hungry {
            parts.push(self.named(&WORDS.hungry_look, i));
        }
        parts.push(self.beast_load(i));
        parts.join(" ")
    }

    /// The weight in the bags against the most it carries, and its oats.
    fn beast_load(&self, i: usize) -> String {
        let b = &self.stable.beasts[i];
        let mut line = WORDS
            .load
            .replace("{n}", &crate::carry::stones(self.pack_weight(b.bags)))
            .replace("{most}", &b.kind.def().carries.to_string());
        if b.oats > 0 {
            line.push(' ');
            line.push_str(&WORDS.oats_left.replace("{n}", &b.oats.to_string()));
        }
        line
    }

    fn beast_within(&self, i: usize, tiles: u32) -> bool {
        let here = self.player().pos;
        self.beast_at(i)
            .is_some_and(|p| p.level == here.level && p.distance(here) <= tiles)
    }

    // ---- the bags ----------------------------------------------------------

    /// The beast whose saddlebags a storage is.
    pub fn bags_of(&self, c: ContainerId) -> Option<usize> {
        self.stable.beasts.iter().position(|b| b.bags == c)
    }

    pub(crate) fn bags_in_reach(&self, i: usize) -> bool {
        self.abroad().is_none() && self.beast_within(i, 1)
    }

    /// What a beast's bags take, in tenths of a stone.
    pub(crate) fn bags_limit(&self, i: usize) -> u32 {
        let most = self.stable.beasts[i].kind.def().carries * 10;
        if self.riding() == Some(i) {
            most.saturating_sub(self.rider_weight())
        } else {
            most
        }
    }

    fn rider_weight(&self) -> u32 {
        RULES.rider * 10 + self.carried_weight()
    }

    pub(crate) fn beast_refuses(&self, i: usize) -> String {
        self.named(&WORDS.refuses, i)
    }

    /// Everything in the bags of the beasts that are out with the looter.
    pub(crate) fn bagged_out(&self) -> Vec<ItemId> {
        self.bagged(|i| self.comes_along(i))
    }

    /// Everything in the bags a buyer in camp can have brought over from
    /// the lines.
    pub(crate) fn bagged_in_camp(&self) -> Vec<ItemId> {
        self.bagged(|_| self.at_camp())
    }

    fn bagged(&self, which: impl Fn(usize) -> bool) -> Vec<ItemId> {
        (0..self.stable.beasts.len())
            .filter(|i| which(*i))
            .flat_map(|i| self.container(self.stable.beasts[i].bags).items())
            .map(|(item, _, _)| item)
            .collect()
    }

    /// The day's bread and water come out of the bags when there are none
    /// in the pack.
    pub(crate) fn food_from_the_bags(&mut self) {
        let near = |w: &Self| {
            w.bagged(|i| {
                w.comes_along(i)
                    && (w.abroad().is_some() || w.larder.on_trail || w.beast_within(i, 12))
            })
        };
        let Some(pack) = self.player_bag().filter(|_| !self.stable.beasts.is_empty()) else {
            return;
        };
        if self.carried_count(ItemKind::Rations) == 0 {
            let bread = near(self)
                .into_iter()
                .find(|i| self.item(*i).kind == ItemKind::Rations);
            if let Some(bread) = bread {
                self.move_to_container(bread, pack, None);
            }
        }
        let full =
            |w: &Self, i: &ItemId| w.item(*i).kind == ItemKind::Waterskin && w.item(*i).fuel > 0;
        if !self.carried_items().iter().any(|i| full(self, i)) {
            let skin = near(self).into_iter().find(|i| full(self, i));
            if let Some(skin) = skin {
                self.move_to_container(skin, pack, None);
            }
        }
    }

    // ---- riding ------------------------------------------------------------

    /// Why the looter cannot get up on a beast, if they cannot.
    fn cannot_ride(&self, i: usize) -> Option<&'static str> {
        let b = self.stable.beasts.get(i)?;
        let health = &self.player().health;
        if self.beast_lame(i) {
            Some(&WORDS.no_lame)
        } else if self.pack_weight(b.bags) + self.rider_weight() > b.kind.def().carries * 10 {
            Some(&WORDS.no_load)
        } else if health.is_down()
            || health.has_untreated_serious(Location::Legs)
            || self.held_by().is_some()
            || self.in_pit()
        {
            Some(&WORDS.no_state)
        } else {
            None
        }
    }

    /// The beast that carries the looter on the road: the one they are on,
    /// or at a signpost and in camp the one they would set out on.
    fn road_beast(&self) -> Option<usize> {
        self.riding().or_else(|| {
            let sets_out = !self.stable.beasts.is_empty()
                && self.abroad().is_none()
                && !self.stable.afoot
                && (self.at_camp() || self.on_first_cairns() || self.by_signpost());
            sets_out.then(|| self.next_mount())?
        })
    }

    fn next_mount(&self) -> Option<usize> {
        (0..self.stable.beasts.len())
            .filter(|i| self.comes_along(*i) && self.cannot_ride(*i).is_none())
            .min_by_key(|i| (self.stable.beasts[*i].hungry, self.stable.beasts[*i].kind))
    }

    /// What a stretch of one ground costs the looter as they go now, in
    /// percent of what it costs on foot. A rider keeps to the pace of
    /// anybody on foot and of the slower beast.
    pub fn ride_percent(&self, h: Option<Hex>, road: bool) -> u32 {
        let Some(on) = self.road_beast() else {
            return 100;
        };
        if self.stable.beasts[on].hungry || !self.hands_out().is_empty() {
            return 100;
        }
        let key = match h {
            _ if road => "road",
            Some(h) => map().ground(h).key.as_str(),
            None => "moor",
        };
        let pace = |b: &Beast| b.kind.def().pace.get(key).copied().unwrap_or(100);
        self.stable
            .beasts
            .iter()
            .enumerate()
            .filter(|(i, _)| self.comes_along(*i))
            .map(|(_, b)| pace(b))
            .max()
            .unwrap_or(100)
    }

    /// The same for a step onto a tile.
    pub(crate) fn step_percent(&self, at: GridPos) -> u32 {
        if self.riding().is_none() {
            return 100;
        }
        let h = self.hexagon();
        let road = h.is_some_and(|h| map().on_road(h))
            && self.levels[at.level].tile(at.x, at.y) == crate::Tile::Path;
        self.ride_percent(h, road)
    }

    /// The turns from the middle of one hexagon to the middle of the next,
    /// as the looter goes now.
    pub fn stretch(&self, from: Hex, to: Hex) -> Option<u64> {
        map().stretch_at(from, to, |h| self.hex_percent(h))
    }

    /// What a whole hexagon costs as the looter goes now, in percent.
    pub fn hex_percent(&self, h: Hex) -> u32 {
        self.ride_percent(Some(h), map().on_road(h))
    }

    /// The turns of the way from one hexagon to another, as the looter goes
    /// now.
    pub fn way_turns(&self, from: Hex, to: Hex) -> Option<u64> {
        map().paced(from, to, |h| self.hex_percent(h))
    }

    /// Who the looter is on, in words, for the map of the country.
    pub fn riding_line(&self) -> Option<String> {
        self.riding().map(|i| self.named(&WORDS.riding, i))
    }

    /// What the key does now: down from the saddle, up into the nearest one,
    /// or a whistle for whatever stands further off.
    pub fn mount_key(&self) -> Action {
        let near = (0..self.stable.beasts.len()).find(|i| {
            (self.abroad().is_some() && self.comes_along(*i) || self.at_hand(*i))
                && self.cannot_ride(*i).is_none()
        });
        let any = (0..self.stable.beasts.len()).find(|i| self.at_hand(*i));
        Action::Beast(match (self.riding(), near.or(any)) {
            (Some(_), _) => BeastAct::Down,
            (_, Some(i)) => BeastAct::Ride(i as u8),
            _ => BeastAct::Whistle,
        })
    }

    /// Whether a beast is at hand: beside the looter, or following them so
    /// close that a word brings it up. They walk two steps behind, and nobody
    /// should have to whistle for what is there.
    fn at_hand(&self, i: usize) -> bool {
        self.beast_within(i, 1)
            || !self.stable.beasts[i].tied && !self.at_camp() && self.beast_within(i, AT_A_WORD)
    }

    /// The bags the looter can reach into from here.
    pub fn bags_at_hand(&self) -> Option<Action> {
        if self.abroad().is_some() {
            return None;
        }
        self.riding()
            .or_else(|| {
                (0..self.stable.beasts.len())
                    .filter(|i| self.at_hand(*i))
                    .min_by_key(|i| self.beast_at(*i).map(|at| at.distance(self.player().pos)))
            })
            .map(|i| Action::Beast(BeastAct::Bags(i as u8)))
    }

    /// Brings one that is at hand up beside the looter.
    fn bring_up(&mut self, i: usize) {
        if self.beast_within(i, 1) {
            return;
        }
        let here = self.player().pos;
        let taken: Vec<_> = self.stable.beasts.iter().filter_map(|b| b.at).collect();
        let to = self.free_near_where(here, 1, |p| !self.under_roof(p) && !taken.contains(&p));
        let b = &mut self.stable.beasts[i];
        b.at = to.or(b.at);
    }

    pub(crate) fn beast_act(&mut self, act: BeastAct, events: &mut Vec<Event>) -> u32 {
        let which = match act {
            BeastAct::Ride(i)
            | BeastAct::Tie(i)
            | BeastAct::Lead(i)
            | BeastAct::Lodge(i)
            | BeastAct::Fetch(i)
            | BeastAct::Unload(i)
            | BeastAct::Bags(i) => Some(i as usize),
            _ => None,
        };
        let abroad = self.abroad().is_some();
        if let Some(i) = which {
            let known = i < self.stable.beasts.len();
            if !known || !abroad && !self.at_hand(i) {
                say(events, &WORDS.no_far);
                return cost::FREE;
            }
            if !abroad {
                self.bring_up(i);
            }
        }
        let i = which.unwrap_or(0);
        match act {
            BeastAct::Ride(_) => {
                let why = if self.at_camp() && !abroad {
                    Some(&*WORDS.no_camp)
                } else if !self.adjacent_enemies().is_empty() {
                    Some(&*WORDS.no_foe)
                } else {
                    self.cannot_ride(i)
                };
                if let Some(why) = why {
                    say(events, self.named(why, i));
                    return cost::FREE;
                }
                self.get_up(i, events);
                return if abroad { cost::FREE } else { 2 * cost::STEP };
            }
            BeastAct::Down => {
                if self.riding().is_none() {
                    events.push(Event::Blocked);
                    return cost::FREE;
                }
                self.get_down(events);
                self.stable.afoot = abroad;
                return if abroad { cost::FREE } else { cost::STEP };
            }
            BeastAct::Tie(_) => {
                if self.riding() == Some(i) {
                    self.get_down(events);
                }
                self.stable.beasts[i].tied = true;
                say(events, self.named(&WORDS.tied, i));
            }
            BeastAct::Lead(_) => {
                self.stable.beasts[i].tied = false;
                say(events, self.named(&WORDS.led, i));
            }
            BeastAct::Lodge(_) | BeastAct::Fetch(_) if !self.at_camp() || abroad => {
                events.push(Event::Blocked);
                return cost::FREE;
            }
            BeastAct::Lodge(_) => {
                self.stable.beasts[i].lodged = true;
                say(events, self.named(&WORDS.lodged, i));
            }
            BeastAct::Fetch(_) => {
                self.stable.beasts[i].lodged = false;
                say(events, self.named(&WORDS.fetched, i));
            }
            BeastAct::Unload(_) => return self.unload_bags(i, events),
            BeastAct::Bags(_) => {
                if !abroad {
                    events.push(Event::ContainerOpened(self.stable.beasts[i].bags));
                }
                return cost::FREE;
            }
            BeastAct::Whistle => {
                let here = self.player().pos;
                // Everything in earshot comes that is not beside them yet.
                let mut far: Vec<usize> = (0..self.stable.beasts.len())
                    .filter(|b| {
                        !self.at_camp() && self.beast_within(*b, 60) && self.riding() != Some(*b)
                    })
                    .collect();
                if far.iter().any(|b| !self.beast_within(*b, 1)) {
                    far.retain(|b| !self.beast_within(*b, 1));
                }
                if far.is_empty() {
                    say(events, &WORDS.whistle_none);
                    return cost::STEP;
                }
                let mut steps = 0;
                for i in far {
                    steps = steps.max(self.beast_at(i).map_or(0, |at| at.distance(here)));
                    self.stable.beasts[i].tied = false;
                    self.bring_up(i);
                    say(events, self.named(&WORDS.whistle, i));
                    cue(events, self.beast_voice(i), here);
                }
                return cost::STEP * (1 + steps / 4);
            }
        }
        cost::STEP
    }

    fn beast_voice(&self, i: usize) -> Sound {
        match self.stable.beasts[i].kind {
            BeastKind::Horse => Sound::Whinny,
            BeastKind::Mule => Sound::Bray,
        }
    }

    fn get_up(&mut self, i: usize, events: &mut Vec<Event>) {
        let abroad = self.abroad().is_some();
        self.stable.riding = Some(i as u8);
        self.stable.afoot = false;
        let b = &mut self.stable.beasts[i];
        b.tied = false;
        // Up in the saddle the looter is where the beast stands.
        if let Some(at) = b.at.filter(|_| !abroad) {
            if self.actor_at(at).is_none() && self.is_passable(at) {
                let from = self.player().pos;
                self.player_mut().pos = at;
                events.push(Event::ActorMoved {
                    actor: ActorId::PLAYER,
                    from,
                    to: at,
                });
            } else {
                let here = self.player().pos;
                self.stable.beasts[i].at = Some(here);
            }
        }
        say(events, self.named(&WORDS.mounted, i));
    }

    fn get_down(&mut self, events: &mut Vec<Event>) {
        if self.stable.riding.take().is_some() {
            say(events, &WORDS.dismounted);
        }
    }

    // ---- round every action ------------------------------------------------

    /// Before an action: nobody digs, rests or climbs from the saddle.
    pub(crate) fn beasts_before(&mut self, action: Action, events: &mut Vec<Event>) {
        if self.riding().is_none() || World::is_country(action) {
            return;
        }
        let from_ground = matches!(action, Action::MoveItem(id, _)
            if matches!(self.item(id).location, ItemLocation::Ground(_)));
        if from_ground || !in_saddle(action) {
            self.get_down(events);
        }
    }

    pub(crate) fn beasts_settle(&mut self, spent: u32, events: &mut Vec<Event>) {
        if self.stable.beasts.is_empty() || spent == 0 || self.over.is_some() {
            return;
        }
        if self.abroad().is_some() {
            self.off_the_ground();
            return;
        }
        let here = self.player().pos;
        if self.at_camp() {
            self.stand_in_lines();
            return;
        }
        if self.task.is_some() || self.resting || self.player().health.is_down() {
            self.get_down(events);
        }
        if !self.is_open_sky(here.level) {
            self.beasts_wait(events);
            return;
        }
        self.beasts_found(events);
        if self.under_roof(here) {
            self.get_down(events);
        }
        self.beasts_follow(here);
        self.catch_breath();
        self.horse_shies(events);
    }

    /// On the map of the country they are simply there.
    fn off_the_ground(&mut self) {
        self.stable.steps.clear();
        self.stable.waiting = None;
        for b in &mut self.stable.beasts {
            (b.at, b.tied) = (None, false);
        }
    }

    /// In camp all of them stand by the gate.
    fn stand_in_lines(&mut self) {
        self.stable.riding = None;
        self.stable.afoot = false;
        self.stable.waiting = None;
        self.stable.steps.clear();
        let (Some(level), Some(gate)) = (self.camp.level, self.camp.gate) else {
            return;
        };
        for i in 0..self.stable.beasts.len() {
            let stands = self.beast_at(i).is_some_and(|p| p.level == level);
            if !stands {
                let taken: Vec<_> = self.stable.beasts.iter().filter_map(|b| b.at).collect();
                self.stable.beasts[i].at = self.free_near_where(gate, 5, |p| {
                    p.distance(gate) >= 2 && taken.iter().all(|t| t.distance(p) >= 2)
                });
            }
            self.stable.beasts[i].tied = false;
        }
    }

    /// Sets down whoever comes along, beside the looter, wherever they have
    /// just come to.
    pub(crate) fn beasts_arrive(&mut self, events: &mut Vec<Event>) {
        if self.stable.beasts.is_empty() {
            return;
        }
        self.stable.steps.clear();
        self.stable.waiting = None;
        for b in &mut self.stable.beasts {
            (b.at, b.tied) = (None, false);
        }
        if self.at_camp() {
            self.stand_in_lines();
            say(events, &WORDS.comes_home);
        } else {
            self.beasts_follow(self.player().pos);
        }
    }

    /// The looter is about to leave this ground, and nobody is left on it.
    pub(crate) fn beasts_gather(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let far = (0..self.stable.beasts.len())
            .filter(|i| self.comes_along(*i) && !self.at_camp())
            .filter_map(|i| Some((self.beast_at(i)?.distance(here), i)))
            .max()
            .filter(|(d, _)| *d > 6);
        if let Some((steps, i)) = far {
            say(events, self.named(&WORDS.collected, i));
            let turns = steps as u64 * self.wild_pace(here) as u64 / 100;
            self.skip(turns, events);
        }
    }

    /// Up at the gate, on whatever will carry them.
    pub(crate) fn mount_for_the_road(&mut self, events: &mut Vec<Event>) {
        if self.riding().is_some() || self.stable.afoot {
            return;
        }
        if let Some(i) = self.next_mount() {
            self.stable.riding = Some(i as u8);
            say(events, self.named(&WORDS.mounted, i));
        }
    }

    /// They walk in the looter's steps, and so never stand before a wall.
    fn beasts_follow(&mut self, here: GridPos) {
        let last = self.stable.steps.last().copied();
        if last.is_some_and(|p| p.level != here.level || p.distance(here) > 2) {
            self.stable.steps.clear();
        }
        if self.under_roof(here) {
            self.beasts_stay_out(here);
            return;
        }
        if last != Some(here) || self.stable.steps.is_empty() {
            self.stable.steps.push(here);
        }
        let behind = self.stable.steps.len().saturating_sub(5);
        self.stable.steps.drain(..behind);
        let mut heel = 2;
        for i in 0..self.stable.beasts.len() {
            if self.stable.beasts[i].lodged {
                self.stable.beasts[i].at = None;
                continue;
            }
            if self.riding() == Some(i) {
                self.stable.beasts[i].at = Some(here);
                continue;
            }
            let at = self.stable.beasts[i].at.filter(|at| at.level == here.level);
            if self.stable.beasts[i].tied && at.is_some() {
                continue;
            }
            let steps = &self.stable.steps;
            let behind = steps[steps.len().saturating_sub(heel + 1)];
            let taken: Vec<_> = self.stable.beasts[..i]
                .iter()
                .filter_map(|b| b.at)
                .collect();
            let free = |p: &GridPos| *p != here && !taken.contains(p) && !self.under_roof(*p);
            let to = match at.filter(|at| at.distance(here) <= 7) {
                Some(at) if at == here || at.distance(here) > heel as u32 => Some(behind),
                other => other,
            };
            self.stable.beasts[i].at = to
                .filter(free)
                .or_else(|| self.free_near_where(here, 2, |p| free(&p)));
            heel += 2;
        }
    }

    /// Whether a place is inside one of the houses that can be walked into.
    fn under_roof(&self, p: GridPos) -> bool {
        self.village_tile(p).is_some() && crate::village::plot_at(p).is_some()
    }

    /// The nearest place under the sky with room for a beast.
    fn outside(&self, from: GridPos, asked: impl Fn(GridPos) -> bool) -> Option<GridPos> {
        (1..=OUTSIDE)
            .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy, r))))
            .filter(|(dx, dy, r)| dx.abs().max(dy.abs()) == *r)
            .map(|(dx, dy, _)| from.offset(dx, dy))
            .find(|p| !self.under_roof(*p) && self.creature_can_enter(*p) && asked(*p))
    }

    /// The looter has gone into a house, and they stand about before it.
    fn beasts_stay_out(&mut self, here: GridPos) {
        for i in 0..self.stable.beasts.len() {
            let b = &self.stable.beasts[i];
            let stands =
                b.at.is_some_and(|at| at.level == here.level && !self.under_roof(at));
            if b.lodged || stands {
                continue;
            }
            let taken: Vec<_> = self.stable.beasts.iter().filter_map(|b| b.at).collect();
            self.stable.beasts[i].at = self.outside(here, |p| !taken.contains(&p));
        }
    }

    /// Whether the looter can be told to run: on their own feet, or on
    /// something that does. Otherwise what it thinks of the idea.
    pub fn runs(&self) -> Result<(), String> {
        match self.riding() {
            Some(i) if self.stable.beasts[i].kind.def().wind == 0 => {
                Err(self.named(&WORDS.no_gallop, i))
            }
            _ => Ok(()),
        }
    }

    /// Whether the looter sits on something with a gallop left in it.
    pub fn can_gallop(&self) -> bool {
        self.riding().is_some_and(|i| {
            let b = &self.stable.beasts[i];
            b.wind > 0 && !b.hungry
        })
    }

    fn catch_breath(&mut self) {
        let now = self.turn();
        for b in &mut self.stable.beasts {
            let most = b.kind.def().wind;
            if b.wind >= most {
                b.breathed = now;
                continue;
            }
            let back = now.saturating_sub(b.breathed) / RULES.breath;
            b.wind = most.min(b.wind.saturating_add(back.min(999) as u16));
            b.breathed += back * RULES.breath;
        }
    }

    /// A gallop, if the beast has one in it. False to go at a walk.
    pub(crate) fn gallops(&mut self, events: &mut Vec<Event>) -> bool {
        let Some(i) = self.riding() else {
            return false;
        };
        let b = &mut self.stable.beasts[i];
        if b.wind > 0 && !b.hungry {
            b.wind -= 1;
            if b.wind == 0 {
                say(events, self.named(&WORDS.blown, i));
            }
            return true;
        }
        if b.kind.def().wind == 0 {
            say(events, self.named(&WORDS.no_gallop, i));
        }
        false
    }

    /// The nearest of the dead that a beast can see as well as the looter.
    fn nearest_dead(&self, from: GridPos, reach: u32) -> Option<GridPos> {
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == from.level
                    && a.pos.distance(from) <= reach
                    && a.kind
                        .stats()
                        .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit))
                    && !self.necro_servant(*id)
                    && self.is_visible(a.pos)
            })
            .map(|(_, a)| a.pos)
            .min_by_key(|p| p.distance(from))
    }

    /// Whether a mule stops short of a step that brings it nearer the dead.
    pub(crate) fn mule_balks(&self, to: GridPos, events: &mut Vec<Event>) -> bool {
        let Some(i) = self
            .riding()
            .filter(|i| self.stable.beasts[*i].kind.def().steady)
        else {
            return false;
        };
        let from = self.player().pos;
        let nearer = self
            .nearest_dead(to, RULES.balks)
            .is_some_and(|dead| dead.distance(to) < dead.distance(from));
        if nearer {
            say(events, self.named(&WORDS.balks, i));
            cue(events, Sound::Bray, from);
        }
        nearer
    }

    fn horse_shies(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let now = self.turn();
        let Some(i) = self
            .riding()
            .filter(|i| !self.stable.beasts[*i].kind.def().steady && now >= self.stable.calm)
        else {
            return;
        };
        let Some(dead) = self.nearest_dead(here, RULES.shies) else {
            return;
        };
        self.stable.calm = now + RULES.calm;
        cue(events, Sound::Whinny, here);
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            Difficulty::Standard,
            vec![Modifier::new(WORDS.saddle.as_str(), RULES.blow)],
        );
        let (stays, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        if stays {
            say(events, self.named(&WORDS.shies, i));
            return;
        }
        say(events, self.named(&WORDS.throws, i));
        self.stable.riding = None;
        let away = |d: i32| GridPos {
            level: here.level,
            x: here.x + (here.x - dead.x).signum() * d,
            y: here.y + (here.y - dead.y).signum() * d,
        };
        let to = (2..=RULES.bolts)
            .rev()
            .map(away)
            .find(|p| *p != here && self.creature_can_enter(*p))
            .or_else(|| self.free_near(here, 3));
        let b = &mut self.stable.beasts[i];
        (b.at, b.tied) = (to, true);
        if fumble {
            self.add_wound(Location::Body, Severity::Light, events);
        }
    }

    // ---- fighting ----------------------------------------------------------

    /// What being up there adds to a blow or takes off a shot.
    pub(crate) fn saddle_modifier(&self, shot: bool) -> Option<Modifier> {
        self.riding()?;
        Some(if shot {
            Modifier::new(WORDS.moving_seat.as_str(), RULES.shot)
        } else {
            Modifier::new(WORDS.from_saddle.as_str(), RULES.blow)
        })
    }

    /// What it is worth on the road to look down on whoever stands there.
    pub(crate) fn seat_modifier(&self) -> Option<Modifier> {
        let b = &self.stable.beasts[self.riding()?];
        Some(Modifier::new(WORDS.saddle.as_str(), b.kind.def().seat))
    }

    /// How much louder than feet.
    pub(crate) fn hooves_loud(&self) -> i32 {
        if self.riding().is_some() {
            RULES.loud
        } else {
            0
        }
    }

    /// A blow that missed the rider.
    pub(crate) fn mount_risks(&mut self, by: ActorKind, events: &mut Vec<Event>) {
        let Some(i) = self.riding() else {
            return;
        };
        // Vermin at its feet are trodden on.
        let small = by.stats().is_some_and(|s| s.family == Family::Vermin);
        if small || !self.play_rng.percent(RULES.struck) {
            return;
        }
        self.stable.beasts[i].lame = self.today() + RULES.lame;
        self.stable.riding = None;
        cue(events, self.beast_voice(i), self.player().pos);
        say(events, self.named(&WORDS.struck, i));
    }

    // ---- left alone --------------------------------------------------------

    /// The looter is under the ground: hour by hour, what comes by.
    fn beasts_wait(&mut self, events: &mut Vec<Event>) {
        let hour = self.turn() / HOUR;
        let Some(settled) = self.stable.waiting else {
            self.stable.waiting = Some(hour);
            self.stable.riding = None;
            self.stable.steps.clear();
            let mut any = false;
            for b in &mut self.stable.beasts {
                b.tied = b.at.is_some();
                any |= b.tied;
            }
            if any {
                say(events, &WORDS.waits);
            }
            return;
        };
        for h in settled..hour {
            self.hour_alone(h);
        }
        self.stable.waiting = Some(hour);
    }

    fn hour_alone(&mut self, hour: u64) {
        if self.no_wandering {
            return;
        }
        let seed = self.region.as_ref().map_or(0, |r| r.seed);
        let mut rng = stage_rng(
            seed ^ hour.wrapping_mul(0x9E37_79B9_7F4A_7C15),
            "beasts alone",
        );
        let alone = &RULES.alone;
        let night = crate::light::day_phase(hour * HOUR) == crate::light::DayPhase::Night;
        let mut chance = if night { alone.night } else { alone.day };
        chance *= 10;
        if self.dog_at().is_some_and(|at| at.level == SURFACE) && !self.dog_is_lame() {
            chance /= 2;
        }
        let there: Vec<usize> = (0..self.stable.beasts.len())
            .filter(|i| self.beast_at(*i).is_some_and(|p| p.level == SURFACE))
            .collect();
        if there.is_empty() || rng.range(1, 1000) as u32 > chance {
            return;
        }
        let i = there[rng.below_incl(there.len() as u32 - 1) as usize];
        if rng.percent(alone.thieves) {
            self.bags_robbed(i);
        } else if self.beast_lame(i) {
            let line = self.named(&WORDS.killed, i);
            self.beast_dies(i);
            self.stable.news.push(line);
        } else {
            self.stable.beasts[i].lame = self.today() + RULES.lame;
            let line = self.named(&WORDS.wolves, i);
            self.stable.news.push(line);
        }
    }

    /// The best of what can be sold. Nobody takes what the story hangs on.
    fn bags_robbed(&mut self, i: usize) {
        let mut worth: Vec<(u32, ItemId)> = self
            .container(self.stable.beasts[i].bags)
            .items()
            .into_iter()
            .map(|(id, _, _)| id)
            .filter(|id| {
                let item = self.item(*id);
                !item.notable
                    && !matches!(
                        item.kind,
                        ItemKind::Letter | ItemKind::Testament | ItemKind::SealStone
                    )
                    && item.errand.is_none()
                    && item.opens.is_none()
                    && item.container.is_none()
                    && !self.promised(*id)
            })
            .map(|id| (self.item(id).value(), id))
            .collect();
        worth.sort_by_key(|(value, id)| (std::cmp::Reverse(*value), id.0));
        worth.truncate(RULES.alone.takes);
        let line = if worth.is_empty() {
            self.named(&WORDS.thief_empty, i)
        } else {
            let names: Vec<String> = worth
                .iter()
                .map(|(_, id)| self.item(*id).display_name())
                .collect();
            self.named(&WORDS.thief, i)
                .replace("{things}", &names.join(", "))
        };
        for (_, id) in worth {
            self.destroy_item(id);
        }
        self.stable.news.push(line);
    }

    /// It is gone, and what was in the bags lies where it stood.
    fn beast_dies(&mut self, i: usize) {
        let b = self.stable.beasts.remove(i);
        self.stable.riding = match self.stable.riding {
            Some(r) if r as usize == i => None,
            Some(r) if r as usize > i => Some(r - 1),
            other => other,
        };
        let at = b.at.unwrap_or(self.player().pos);
        for (item, _, _) in self.container(b.bags).items() {
            self.detach(item);
            self.reattach(item, ItemLocation::Ground(at), None);
        }
    }

    fn beasts_found(&mut self, events: &mut Vec<Event>) {
        if self.stable.waiting.take().is_none() {
            return;
        }
        for line in std::mem::take(&mut self.stable.news) {
            say(events, line);
        }
        for b in &mut self.stable.beasts {
            b.tied = false;
        }
    }

    // ---- every dawn --------------------------------------------------------

    /// There is hay in camp and grass on open ground. Under trees, in the
    /// marsh and on the mountains a horse wants oats.
    pub(crate) fn beasts_at_dawn(&mut self, events: &mut Vec<Event>) {
        if self.stable.beasts.is_empty() {
            return;
        }
        let today = self.today();
        let on = map().ground(self.country_here());
        let grass = !matches!(on.key.as_str(), "pines" | "oaks" | "marsh" | "mountains");
        for i in 0..self.stable.beasts.len() {
            let away = self.comes_along(i) && (!self.at_camp() || self.larder.on_trail);
            let b = &mut self.stable.beasts[i];
            let picky = b.kind.def().picky;
            let was = b.hungry;
            b.hungry = false;
            let mut line = None;
            if away && !grass && picky {
                if b.oats > 0 {
                    b.oats -= 1;
                    line = Some(&WORDS.ate_oats);
                } else {
                    b.hungry = true;
                    line = (!was).then_some(&WORDS.hungry);
                }
            }
            let sound = b.lame == today;
            if let Some(line) = line {
                say(events, self.named(line, i));
            }
            if sound {
                say(events, self.named(&WORDS.sound, i));
            }
        }
    }

    // ---- business ----------------------------------------------------------

    /// What the smith in the village and the camp's outfitter have to say
    /// about horses.
    pub(crate) fn stable_offers(&self, trader: Trader) -> Vec<Offer> {
        let funds = self.funds();
        let offer = |label: String, price: u32, deal, note: String, bar: Option<String>| {
            let bar =
                bar.or_else(|| (price > funds).then(|| crate::village::cannot_pay().to_string()));
            Offer {
                label,
                price: (price > 0).then_some(price),
                deal: Deal::Stable(deal),
                live: bar.is_none(),
                note: bar.unwrap_or(note),
            }
        };
        let mut out = Vec::new();
        match trader {
            Trader::Farrier => {
                for kind in BeastKind::ALL {
                    let full = self.stable.beasts.len() >= RULES.most;
                    let note =
                        WORDS.buy_notes[&kind].replace("{n}", &kind.def().carries.to_string());
                    out.push(offer(
                        WORDS.buy.replace("{beast}", kind.name()),
                        self.beast_price(kind),
                        StableDeal::Buy(kind),
                        note,
                        full.then(|| WORDS.full.clone()),
                    ));
                }
                for i in 0..self.stable.beasts.len() {
                    let bags = self.stable.beasts[i].bags;
                    let bar = if !self.beast_within(i, 30) {
                        Some(WORDS.sell_away.clone())
                    } else if !self.container(bags).items().is_empty() {
                        Some(WORDS.sell_loaded.clone())
                    } else {
                        None
                    };
                    let label = format!(
                        "{} (+{})",
                        self.named(&WORDS.sell, i),
                        silver(self.beast_worth(i))
                    );
                    let note = WORDS.sell_note.clone();
                    out.push(offer(label, 0, StableDeal::Sell(i as u8), note, bar));
                }
            }
            Trader::Outfitter if self.stable.beasts.is_empty() => {
                let bar = Some(WORDS.word_note.clone());
                out.push(offer(
                    WORDS.word.clone(),
                    0,
                    StableDeal::Word,
                    String::new(),
                    bar,
                ));
            }
            Trader::Outfitter => {
                for i in 0..self.stable.beasts.len() {
                    let b = &self.stable.beasts[i];
                    if !b.kind.def().picky {
                        continue;
                    }
                    let label = self
                        .named(&WORDS.oats, i)
                        .replace("{n}", &RULES.oats.days.to_string());
                    let full = b.oats + RULES.oats.days > RULES.oats.most;
                    out.push(offer(
                        label,
                        RULES.oats.price,
                        StableDeal::Oats(i as u8),
                        WORDS.oats_note.clone(),
                        full.then(|| WORDS.oats_full.clone()),
                    ));
                }
            }
            _ => {}
        }
        out
    }

    fn beast_price(&self, kind: BeastKind) -> u32 {
        // Like his other goods, never cheaper for a friend: he buys them back.
        kind.def().price.max(self.village_charge(kind.def().price))
    }

    fn beast_worth(&self, i: usize) -> u32 {
        let whole = self.stable.beasts[i].kind.def().price * RULES.resale / 100;
        if self.beast_lame(i) {
            whole / 2
        } else {
            whole
        }
    }

    /// Carries out what [`World::stable_offers`] has just found live.
    pub(crate) fn stable_deal(&mut self, deal: StableDeal, events: &mut Vec<Event>) {
        match deal {
            StableDeal::Buy(kind) => {
                self.pay(self.beast_price(kind), events);
                let i = self.new_beast(kind);
                say(events, self.named(&WORDS.bought[&kind], i));
                cue(events, self.beast_voice(i), self.player().pos);
            }
            StableDeal::Sell(i) => {
                let i = i as usize;
                let worth = self.beast_worth(i);
                say(events, self.named(&WORDS.sold, i));
                self.beast_dies(i);
                self.earn(worth, events);
            }
            StableDeal::Oats(i) => {
                self.pay(RULES.oats.price, events);
                self.stable.beasts[i as usize].oats += RULES.oats.days;
                say(events, self.named(&WORDS.oats_bought, i as usize));
            }
            StableDeal::Word => return,
        }
        events.push(Event::Paid);
    }

    fn new_beast(&mut self, kind: BeastKind) -> usize {
        let seed = self.region.as_ref().map_or(0, |r| r.seed);
        let names = WORDS.names[&kind].len() as u32;
        let first = stage_rng(seed, "beast names").below_incl(names - 1);
        let def = kind.def();
        let bags = ContainerId(self.containers.len() as u32);
        self.containers.push(Container::new(def.bags.0, def.bags.1));
        let at = self.outside(self.player().pos, |_| true);
        self.stable.beasts.push(Beast {
            kind,
            name: ((first + self.stable.had as u32) % names) as u8,
            at,
            bags,
            tied: false,
            lodged: false,
            oats: if def.picky { RULES.oats.days } else { 0 },
            hungry: false,
            lame: 0,
            wind: def.wind,
            breathed: self.turn(),
        });
        self.stable.had = self.stable.had.wrapping_add(1);
        self.stable.beasts.len() - 1
    }

    fn unload_bags(&mut self, i: usize, events: &mut Vec<Event>) -> u32 {
        let chest = self
            .structures()
            .find(|(_, s)| {
                s.kind == StructureKind::Chest && !s.gone && Some(s.pos.level) == self.camp.level
            })
            .and_then(|(_, s)| s.container);
        let Some(chest) = chest.filter(|_| self.at_camp()) else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        let bags = self.stable.beasts[i].bags;
        let items = self.container(bags).items();
        if items.is_empty() {
            say(events, &WORDS.empty_bags);
            return cost::FREE;
        }
        for (id, _, _) in &items {
            self.move_to_container(*id, chest, None);
        }
        let left = !self.container(bags).items().is_empty();
        say(
            events,
            if left {
                &WORDS.unloaded_part
            } else {
                &WORDS.unloaded
            },
        );
        cost::STEP * 20
    }

    // ---- the menu over a tile ----------------------------------------------

    /// The beast on a tile, for its name and its menu.
    pub fn beast_on(&self, at: GridPos) -> Option<usize> {
        if self.abroad().is_some() {
            return None;
        }
        (0..self.stable.beasts.len()).find(|i| self.beast_at(*i) == Some(at))
    }

    pub(crate) fn beast_lines(&self, at: GridPos) -> Vec<MenuLine> {
        let Some(i) = self.beast_on(at).filter(|i| self.at_hand(*i)) else {
            return Vec::new();
        };
        let b = &self.stable.beasts[i];
        let n = i as u8;
        let line = |words: &str, note: String, live, act| {
            MenuLine::new(self.named(words, i), note, live, Action::Beast(act))
        };
        let load = self.beast_load(i);
        if self.riding() == Some(i) {
            return vec![
                line(&WORDS.down, String::new(), true, BeastAct::Down),
                line(&WORDS.open, load, true, BeastAct::Bags(n)),
            ];
        }
        if self.at_camp() {
            let along = if b.lodged {
                line(&WORDS.fetch, String::new(), true, BeastAct::Fetch(n))
            } else {
                line(&WORDS.lodge, String::new(), true, BeastAct::Lodge(n))
            };
            let any = !self.container(b.bags).items().is_empty();
            let bar = if any { "" } else { &WORDS.empty_bags };
            return vec![
                line(&WORDS.open, load, true, BeastAct::Bags(n)),
                line(&WORDS.unload, bar.into(), any, BeastAct::Unload(n)),
                along,
            ];
        }
        let why = self.cannot_ride(i).map(|why| self.named(why, i));
        let live = why.is_none();
        let rope = if b.tied {
            line(&WORDS.lead, String::new(), true, BeastAct::Lead(n))
        } else {
            line(&WORDS.tie, String::new(), true, BeastAct::Tie(n))
        };
        vec![
            line(
                &WORDS.ride,
                why.unwrap_or_default(),
                live,
                BeastAct::Ride(n),
            ),
            line(&WORDS.open, load, true, BeastAct::Bags(n)),
            rope,
        ]
    }

    // ---- from ground to ground, and from looter to looter --------------------

    /// The next looter has what stood in the camp's lines. What was out with
    /// the last one is gone.
    pub(crate) fn beasts_pass_on(&mut self) {
        self.stable.riding = None;
        self.stable.waiting = None;
        self.stable.news.clear();
        self.stable.afoot = false;
        let camp = self.camp.level;
        for i in (0..self.stable.beasts.len()).rev() {
            let b = &self.stable.beasts[i];
            let home = b.lodged || b.at.is_some_and(|p| Some(p.level) == camp);
            if !home {
                let gone = self.stable.beasts.remove(i);
                for (item, _, _) in self.container(gone.bags).items() {
                    self.destroy_item(item);
                }
            }
        }
        self.stand_in_lines();
    }

    // ---- for the test scripts ----------------------------------------------

    /// "horse" and "mule" give the looter one, "ride" and "down" as they
    /// say, "lame", "hungry" and "blown" as they say of the first, "load"
    /// puts something in its bags, and "dead" sets one of the dead down
    /// near by.
    #[doc(hidden)]
    pub fn qa_beasts(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let today = self.today();
        match what {
            "horse" | "mule" => {
                let kind = if what == "horse" {
                    BeastKind::Horse
                } else {
                    BeastKind::Mule
                };
                if self.stable.beasts.len() < RULES.most {
                    self.new_beast(kind);
                }
                if self.at_camp() {
                    self.stand_in_lines();
                }
            }
            "silver" => {
                self.earn(6000, &mut events);
            }
            "ride" => {
                if let Some(i) = self.next_mount() {
                    self.get_up(i, &mut events);
                }
            }
            "down" => self.get_down(&mut events),
            "load" => {
                let at = self.player().pos;
                if let Some(b) = self.stable.beasts.first().map(|b| b.bags) {
                    for kind in [ItemKind::Rope, ItemKind::Rations, ItemKind::Torch] {
                        let find = crate::loot::Find::plain(kind);
                        if let Some(id) = self.put(find, ItemLocation::Ground(at)) {
                            self.move_to_container(id, b, None);
                        }
                    }
                }
            }
            "dead" => {
                let here = self.player().pos;
                if let Some(at) = self.free_near_where(here, 3, |p| p.distance(here) >= 2) {
                    self.spawn_actor(ActorKind::Shambler, at);
                }
            }
            _ => {
                if let Some(b) = self.stable.beasts.first_mut() {
                    match what {
                        "lame" => b.lame = today + RULES.lame,
                        "hungry" => (b.hungry, b.oats) = (true, 0),
                        "blown" => b.wind = 0,
                        _ => {}
                    }
                }
            }
        }
        self.refresh_sight();
        events
    }

    pub fn beasts_state(&self) -> String {
        let each: Vec<String> = (0..self.stable.beasts.len())
            .map(|i| {
                let b = &self.stable.beasts[i];
                format!(
                    "{:?} at {:?} tied {} lodged {} lame {} hungry {} oats {} wind {} bags {}",
                    b.kind,
                    b.at.map(|p| (p.level, p.x, p.y)),
                    b.tied,
                    b.lodged,
                    self.beast_lame(i),
                    b.hungry,
                    b.oats,
                    b.wind,
                    self.container(b.bags).items().len()
                )
            })
            .collect();
        format!(
            "riding {:?} beasts [{}]",
            self.stable.riding,
            each.join("; ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bushcraft::tests::later;
    use crate::geom::Dir8;
    use crate::light::{DAY_TURNS, NIGHT_TURNS};
    use crate::loot::Find;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};

    /// A hexagon of one kind of ground, away from every road and place.
    fn hex_of(key: &str) -> Hex {
        let m = map();
        m.hexes()
            .find(|h| {
                let plain = |h: &Hex| {
                    m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h) && *h != m.camp()
                };
                plain(h) && m.beside(*h).iter().any(plain)
            })
            .unwrap()
    }

    /// A looter with a beast on such ground, and nothing about.
    fn out(key: &str, kind: BeastKind) -> (World, MemoryShelf) {
        let mut w = abroad(7, hex_of(key));
        let mut shelf = MemoryShelf::default();
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.new_beast(kind);
        (w, shelf)
    }

    fn told(events: &[Event], line: &str) -> bool {
        let part = line.split("{name}").max_by_key(|p| p.len()).unwrap();
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(part)))
    }

    fn free_way(w: &World) -> Dir8 {
        let here = w.player().pos;
        Dir8::ALL
            .into_iter()
            .find(|d| {
                let to = here.offset(d.delta().0, d.delta().1);
                let tile = w.levels[to.level].tile(to.x, to.y);
                w.creature_can_enter(to) && matches!(tile, crate::Tile::Grass { .. })
            })
            .or_else(|| {
                Dir8::ALL
                    .into_iter()
                    .find(|d| w.creature_can_enter(here.offset(d.delta().0, d.delta().1)))
            })
            .unwrap()
    }

    fn put_in_bags(w: &mut World, kind: ItemKind) -> ItemId {
        let bags = w.stable.beasts[0].bags;
        let at = w.player().pos;
        let id = w.put(Find::plain(kind), ItemLocation::Ground(at)).unwrap();
        assert!(w.move_to_container(id, bags, None));
        id
    }

    #[test]
    fn a_ride_is_as_quick_on_the_ground_as_on_the_map() {
        for (key, kind, percent) in [
            ("moor", BeastKind::Horse, 50),
            ("moor", BeastKind::Mule, 75),
            ("mountains", BeastKind::Horse, 100),
            ("mountains", BeastKind::Mule, 70),
        ] {
            let (mut w, _) = out(key, kind);
            let m = map();
            let h = w.hexagon().unwrap();
            let next = m
                .beside(h)
                .into_iter()
                .find(|n| m.ground(*n).key == key && !m.on_road(*n) && !m.is_place(*n))
                .unwrap();
            let foot = m.stretch(h, next).unwrap();
            assert_eq!(w.stretch(h, next), Some(foot), "still on foot");
            let turn = w.turn();
            w.perform(Action::Beast(BeastAct::Ride(0)));
            assert_eq!(w.riding(), Some(0));
            assert_eq!(w.turn(), turn + 2);
            assert_eq!(w.stretch(h, next), Some(foot * percent / 100));
            let dir = free_way(&w);
            let before = w.time;
            let mut events = Vec::new();
            let cost = w.player_step_walking(dir, &mut events);
            assert_eq!(w.time, before);
            let to = w.player().pos;
            assert_eq!(
                cost as u64,
                w.wild_pace(to) as u64 * percent / 100,
                "{key} {kind:?}"
            );
            w.beasts_settle(cost, &mut events);
            assert_eq!(w.beast_at(0), Some(to));
        }
    }

    #[test]
    fn one_beast_follows_and_carries_and_two_do_not_share_a_tile() {
        let (mut w, _) = out("moor", BeastKind::Mule);
        w.new_beast(BeastKind::Horse);
        for _ in 0..12 {
            let dir = free_way(&w);
            w.perform(Action::Move(dir));
            let here = w.player().pos;
            let (a, b) = (w.beast_at(0).unwrap(), w.beast_at(1).unwrap());
            assert!(a != b && a != here && b != here);
            assert!(a.distance(here) <= 7 && b.distance(here) <= 7);
        }
        // Two steps behind is at hand: no whistle is wanted, and what is
        // asked of one brings it up beside the looter.
        let back = w.player().pos;
        w.stable.beasts[0].at = w.free_near_where(back, 3, |p| p.distance(back) == 3);
        w.stable.beasts[1].at = w.free_near_where(back, 2, |p| p.distance(back) == 2);
        assert_eq!(w.mount_key(), Action::Beast(BeastAct::Ride(0)));
        assert_eq!(w.bags_at_hand(), Some(Action::Beast(BeastAct::Bags(1))));
        let off = w.beast_at(1).unwrap();
        assert_eq!(w.beast_lines(off).len(), 3, "and so is the menu over it");
        w.perform(Action::Beast(BeastAct::Bags(1)));
        let up = w.beast_at(1).unwrap();
        assert!(w.beast_within(1, 1) && w.beast_at(0) != Some(up));
        // Tied, it stays; on a whistle it comes.
        let at = w.beast_at(0).unwrap();
        let near = w.free_near(at, 1).unwrap();
        w.player_mut().pos = near;
        w.perform(Action::Beast(BeastAct::Tie(0)));
        for _ in 0..12 {
            let dir = free_way(&w);
            w.perform(Action::Run(dir));
        }
        assert_eq!(w.beast_at(0), Some(at));
        let far = w.free_near(at.offset(20, 0), 12).unwrap();
        w.player_mut().pos = far;
        let events = w.perform(Action::Beast(BeastAct::Whistle));
        assert!(told(&events, &WORDS.whistle));
        assert!(w.beast_at(0).unwrap().distance(far) <= 2);
    }

    #[test]
    fn a_heavy_load_leaves_no_room_for_a_rider() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        assert!(w.cannot_ride(0).is_none());
        let bags = w.stable.beasts[0].bags;
        assert!(w.storages_in_reach().contains(&bags));
        assert_eq!(w.storage_name(bags), WORDS.bags);
        // Heavy enough that it carries the bags or the looter, not both.
        let limit = BeastKind::Horse.def().carries * 10;
        let rope = put_in_bags(&mut w, ItemKind::Rope);
        while w.pack_weight(bags) + w.rider_weight() <= limit {
            w.items[rope.0 as usize].count += 1;
        }
        assert!(w.pack_weight(bags) <= limit);
        while w.pack_weight(bags) <= limit {
            w.items[rope.0 as usize].count += 1;
        }
        // Nothing more goes in.
        let at = w.player().pos;
        let more = w
            .put(Find::plain(ItemKind::Pickaxe), ItemLocation::Ground(at))
            .unwrap();
        let events = w.perform(Action::MoveItem(
            more,
            crate::ItemDest::Container(bags, None),
        ));
        assert!(told(&events, &WORDS.refuses), "{events:?}");
        assert_ne!(w.item(more).location, ItemLocation::Container(bags));
        let events = w.perform(Action::Beast(BeastAct::Ride(0)));
        assert!(told(&events, &WORDS.no_load), "{events:?}");
        assert_eq!(w.riding(), None);
    }

    #[test]
    fn beasts_bags_and_dog_go_over_the_edge_with_the_looter() {
        let (mut w, mut shelf) = out("moor", BeastKind::Horse);
        w.take_dog(&mut Vec::new());
        put_in_bags(&mut w, ItemKind::Rope);
        w.perform(Action::Beast(BeastAct::Ride(0)));
        let name = w.beast_name(0);
        wild::to_map(&mut w, &mut shelf).unwrap();
        assert!(w.has_dog());
        assert_eq!((w.riding(), w.beast_at(0)), (Some(0), None));
        let m = map();
        let from = w.abroad().unwrap();
        let to = m
            .beside(from)
            .into_iter()
            .find(|h| m.turns(*h).is_some() && w.field_on(*h).is_none() && *h != m.camp())
            .unwrap();
        let (turn, ride) = (w.turn(), w.stretch(from, to).unwrap());
        assert!(ride < m.stretch(from, to).unwrap());
        w.perform(Action::Cross(to));
        assert_eq!(w.turn() - turn, ride);
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.has_dog(), "the dog is not left behind either");
        assert_eq!(w.beast_name(0), name);
        assert_eq!(w.riding(), Some(0));
        assert_eq!(w.beast_at(0), Some(w.player().pos));
        let bags = w.container(w.stable.beasts[0].bags).items();
        assert_eq!(bags.len(), 1);
        assert_eq!(w.item(bags[0].0).kind, ItemKind::Rope);
    }

    #[test]
    fn work_and_mounds_are_done_on_foot() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        w.perform(Action::Beast(BeastAct::Ride(0)));
        w.perform(Action::Listen);
        assert_eq!(w.riding(), Some(0));
        let events = w.perform(Action::Search);
        assert!(told(&events, &WORDS.dismounted));
        assert_eq!(w.riding(), None);
        // It gives up the looter's tile.
        assert_ne!(w.beast_at(0), Some(w.player().pos));
        w.stable.riding = Some(0);
        let up = w.player().pos;
        w.stable.beasts[0].at = Some(up);
        w.player_mut().pos.level = 1;
        let mut events = Vec::new();
        w.beasts_settle(100, &mut events);
        assert!(told(&events, &WORDS.waits));
        assert_eq!((w.riding(), w.beast_at(0)), (None, Some(up)));
        assert!(!w.bags_in_reach(0));
    }

    #[test]
    fn what_is_left_alone_is_not_always_found_as_it_was() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        w.no_wandering = false;
        let up = w.player().pos;
        let rope = put_in_bags(&mut w, ItemKind::Rope);
        let ring = put_in_bags(&mut w, ItemKind::Ring);
        w.bags_robbed(0);
        assert_eq!(w.item(ring).location, ItemLocation::Gone);
        assert_eq!(w.item(rope).location, ItemLocation::Gone);
        assert!(w.stable.news.pop().unwrap().contains(w.beast_name(0)));
        // Days under the ground end badly, sooner or later.
        w.player_mut().pos.level = 1;
        let mut hours = 0;
        w.beasts_settle(100, &mut Vec::new());
        while !w.stable.beasts.is_empty() && hours < 5000 {
            put_in_bags_below(&mut w);
            later(&mut w, HOUR);
            hours += 1;
            w.beasts_settle(100, &mut Vec::new());
        }
        assert!((50..5000).contains(&hours), "{hours}");
        w.player_mut().pos = up;
        w.new_beast(BeastKind::Mule);
        let mut events = Vec::new();
        w.beasts_settle(100, &mut events);
        assert!(told(&events, &WORDS.killed), "{events:?}");
        assert!(w.stable.waiting.is_none() && w.stable.news.is_empty());
    }

    fn put_in_bags_below(w: &mut World) {
        let bags = w.stable.beasts[0].bags;
        if w.container(bags).items().is_empty() {
            put_in_bags(w, ItemKind::Rope);
        }
    }

    #[test]
    fn they_stay_out_of_the_houses_and_answer_out_on_the_map() {
        let village = crate::country::map().village();
        let mut w = abroad(7, village);
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w.qa_village("noon");
        w.new_beast(BeastKind::Horse);
        w.stable.riding = Some(0);
        w.qa_village("farrier");
        let within = w.player().pos;
        assert!(w.under_roof(within));
        w.perform(Action::Wait);
        assert!(w.riding().is_none());
        let at = w.beast_at(0).unwrap();
        assert!(!w.under_roof(at) && at.distance(within) <= OUTSIDE as u32);
        w.new_beast(BeastKind::Mule);
        assert!(!w.under_roof(w.beast_at(1).unwrap()));

        // Out on the map they are at hand, and the key works.
        w.country.at = Some(village);
        w.perform(w.mount_key());
        assert!(w.riding().is_some());
        w.perform(w.mount_key());
        assert!(w.riding().is_none());
    }

    #[test]
    fn a_short_trip_below_is_mostly_safe() {
        // Four hours by day, over many seeds of the hour.
        let (mut w, _) = out("moor", BeastKind::Mule);
        w.no_wandering = false;
        let day = (DAY_TURNS + NIGHT_TURNS) / HOUR;
        let mut met = 0;
        for d in 0..400 {
            for h in 2..6 {
                w.hour_alone(d * day + h);
            }
            met += w.stable.news.len();
            w.stable.news.clear();
            if w.stable.beasts.is_empty() {
                w.new_beast(BeastKind::Mule);
            }
            w.stable.beasts[0].lame = 0;
        }
        assert!((4..=32).contains(&met), "{met} of 400 trips");
    }

    #[test]
    fn a_horse_shies_from_the_dead_and_a_mule_stops() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        w.perform(Action::Beast(BeastAct::Ride(0)));
        // A thief sits nearly anything. A knight does not.
        w.player_mut().character = crate::Background::Knight.character();
        let here = w.player().pos;
        let at = w
            .free_near_where(here, 4, |p| p.distance(here) == 3)
            .unwrap();
        w.spawn_actor(ActorKind::Shambler, at);
        w.refresh_sight();
        let (mut thrown, mut stayed) = (0, 0);
        for _ in 0..60 {
            w.stable.riding = Some(0);
            w.stable.calm = 0;
            let mut events = Vec::new();
            w.horse_shies(&mut events);
            if w.riding().is_some() {
                stayed += 1;
            } else {
                thrown += 1;
                assert!(told(&events, &WORDS.throws));
                assert!(w.stable.beasts[0].tied);
            }
        }
        assert!(thrown > 5 && stayed > 5, "{thrown} {stayed}");
        w.stable.beasts[0].kind = BeastKind::Mule;
        w.stable.riding = Some(0);
        let mut events = Vec::new();
        w.horse_shies(&mut events);
        assert!(events.is_empty());
        let step = |to: GridPos| here.offset((to.x - here.x).signum(), (to.y - here.y).signum());
        assert!(w.mule_balks(step(at), &mut events));
        let away = here.offset(here.x - step(at).x, here.y - step(at).y);
        assert!(!w.mule_balks(away, &mut events));
    }

    #[test]
    fn a_rider_strikes_down_and_shoots_badly_and_the_beast_is_in_the_way() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        assert!(w.saddle_modifier(false).is_none() && w.seat_modifier().is_none());
        w.perform(Action::Beast(BeastAct::Ride(0)));
        assert_eq!(w.saddle_modifier(false).unwrap().value, 1);
        assert_eq!(w.saddle_modifier(true).unwrap().value, -2);
        assert_eq!(w.trail_modifiers().last().unwrap().value, 2);
        let mut misses = 0;
        while w.riding().is_some() {
            w.mount_risks(ActorKind::Wolf, &mut Vec::new());
            misses += 1;
            assert!(misses < 200);
        }
        assert!(w.beast_lame(0));
        let events = w.perform(Action::Beast(BeastAct::Ride(0)));
        assert!(told(&events, &WORDS.no_lame));
        later(&mut w, (DAY_TURNS + NIGHT_TURNS) * RULES.lame);
        assert!(!w.beast_lame(0));
    }

    #[test]
    fn a_gallop_ends_when_the_horse_is_blown_and_a_mule_has_none() {
        let (mut w, _) = out("moor", BeastKind::Horse);
        w.perform(Action::Beast(BeastAct::Ride(0)));
        let stamina = w.player().stamina;
        let mut quick = 0;
        while w.gallops(&mut Vec::new()) {
            quick += 1;
            assert!(quick < 100);
        }
        assert_eq!(quick, 40);
        assert_eq!(w.player().stamina, stamina);
        later(&mut w, 30);
        w.catch_breath();
        assert_eq!(w.stable.beasts[0].wind, 10);
        w.stable.beasts[0].kind = BeastKind::Mule;
        w.stable.beasts[0].wind = 0;
        let mut events = Vec::new();
        assert!(!w.gallops(&mut events));
        assert!(told(&events, &WORDS.no_gallop));
    }

    #[test]
    fn a_horse_wants_oats_where_there_is_no_grass() {
        let (mut w, _) = out("pines", BeastKind::Horse);
        let mut events = Vec::new();
        for _ in 0..RULES.oats.days {
            w.beasts_at_dawn(&mut events);
            assert!(!w.stable.beasts[0].hungry);
        }
        assert!(told(&events, &WORDS.ate_oats));
        w.beasts_at_dawn(&mut events);
        assert!(w.stable.beasts[0].hungry && told(&events, &WORDS.hungry));
        w.stable.riding = Some(0);
        assert_eq!(w.ride_percent(w.hexagon(), false), 100);
        let (mut w, _) = out("pines", BeastKind::Mule);
        w.beasts_at_dawn(&mut events);
        assert!(!w.stable.beasts[0].hungry);
        let (mut w, _) = out("moor", BeastKind::Horse);
        w.beasts_at_dawn(&mut events);
        assert_eq!(w.stable.beasts[0].oats, RULES.oats.days, "it grazes");
    }

    #[test]
    fn bread_and_water_come_out_of_the_bags() {
        let (mut w, _) = out("moor", BeastKind::Mule);
        for id in w.carried_items() {
            if matches!(w.item(id).kind, ItemKind::Rations | ItemKind::Waterskin) {
                w.destroy_item(id);
            }
        }
        put_in_bags(&mut w, ItemKind::Rations);
        w.food_from_the_bags();
        assert!(w.carried_count(ItemKind::Rations) > 0);
    }

    fn in_camp(kind: BeastKind) -> World {
        let mut w = abroad(7, hex_of("moor"));
        w.new_beast(kind);
        w.leave_country();
        let mut events = Vec::new();
        w.arrive_at_camp(100, &mut events);
        assert!(told(&events, &WORDS.comes_home));
        w
    }

    #[test]
    fn in_camp_they_stand_in_the_lines_and_the_bags_can_be_sold_from() {
        let mut w = in_camp(BeastKind::Mule);
        let gate = w.camp.gate.unwrap();
        assert!(w.beast_at(0).unwrap().distance(gate) <= 8);
        let rope = put_in_bags(&mut w, ItemKind::Ring);
        assert!(w
            .bids(Trader::Fence)
            .iter()
            .any(|(id, price, _)| *id == rope && *price > 0));
        let at = w.free_near(w.beast_at(0).unwrap(), 1).unwrap();
        w.player_mut().pos = at;
        let events = w.perform(Action::Beast(BeastAct::Ride(0)));
        assert!(told(&events, &WORDS.no_camp));
        w.perform(Action::Beast(BeastAct::Unload(0)));
        assert_ne!(
            w.item(rope).location,
            ItemLocation::Container(w.stable.beasts[0].bags)
        );
        // Left in the lines, it does not come, and takes no looter home.
        let field = w.region.as_ref().unwrap().here;
        let foot = w.trail_turns_of(field);
        assert!(w.trail_ridden() < foot);
        w.perform(Action::Beast(BeastAct::Lodge(0)));
        assert_eq!(w.trail_ridden(), foot);
        w.travel(&mut Vec::new());
        assert!(!w.at_camp());
        assert_eq!((w.riding(), w.beast_at(0)), (None, None));
        w.perform(Action::Wait);
        assert_eq!(w.beast_at(0), None);
        w.travel(&mut Vec::new());
        assert!(w.at_camp() && w.beast_at(0).is_some());
    }

    #[test]
    fn the_whole_trail_is_ridden_both_ways() {
        let mut w = in_camp(BeastKind::Horse);
        let (foot, ride, turn) = (w.trail_turns(), w.trail_ridden(), w.turn());
        assert!(ride <= foot * 2 / 3, "{ride} of {foot}");
        w.travel(&mut Vec::new());
        assert_eq!(w.turn() - turn, ride);
        assert_eq!(w.riding(), Some(0));
        assert_eq!(w.beast_at(0), Some(w.player().pos));
        let turn = w.turn();
        w.travel(&mut Vec::new());
        assert_eq!(w.turn() - turn, ride);
        assert!(w.at_camp() && w.riding().is_none());
    }

    #[test]
    fn a_hungry_horse_is_no_quicker_than_the_looter() {
        let mut w = in_camp(BeastKind::Horse);
        assert!(w.trail_ridden() < w.trail_turns());
        w.stable.beasts[0].hungry = true;
        assert_eq!(w.trail_ridden(), w.trail_turns());
    }

    #[test]
    fn the_next_looter_has_what_stood_in_the_lines() {
        use crate::background::Background;
        let b = Background::Thief;
        let mut w = in_camp(BeastKind::Mule);
        w.take_the_tent("Bors", b.character(), Some(b));
        assert_eq!(w.beasts().len(), 1);
        let mut w = in_camp(BeastKind::Mule);
        w.new_beast(BeastKind::Horse);
        w.perform(Action::Wait);
        w.stable.beasts[0].lodged = true;
        w.stable.beasts[1].at = Some(GridPos::new(SURFACE, 5, 5));
        w.take_the_tent("Bors", b.character(), Some(b));
        assert_eq!(w.beasts().len(), 1);
        assert_eq!(w.beasts()[0].kind, BeastKind::Mule);
    }

    #[test]
    fn the_smith_sells_two_and_buys_them_back() {
        let mut w = abroad(7, map().village());
        w.earn(6000, &mut Vec::new());
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w.qa_village("noon");
        w.qa_village("farrier");
        let deal = |d| Action::Deal(Deal::Stable(d));
        let before = w.purse();
        let events = w.perform(deal(StableDeal::Buy(BeastKind::Horse)));
        assert!(events.contains(&Event::Paid), "{events:?}");
        let price = before - w.purse();
        assert_eq!(price, w.beast_price(BeastKind::Horse));
        w.perform(deal(StableDeal::Buy(BeastKind::Mule)));
        assert_eq!(w.beasts().len(), 2);
        let events = w.perform(deal(StableDeal::Buy(BeastKind::Mule)));
        assert!(told(&events, &WORDS.full));
        put_in_bags(&mut w, ItemKind::Rope);
        let events = w.perform(deal(StableDeal::Sell(0)));
        assert!(told(&events, &WORDS.sell_loaded));
        for (id, _, _) in w.container(w.stable.beasts[0].bags).items() {
            w.destroy_item(id);
        }
        let before = w.purse();
        w.perform(deal(StableDeal::Sell(0)));
        assert_eq!(w.beasts().len(), 1);
        let back = w.purse() - before;
        assert!(back > 0 && back < price, "{back} of {price}");
        assert!(w.offers(Trader::Farrier).len() >= 3);
    }

    #[test]
    fn the_outfitter_has_oats_or_says_where_to_go() {
        let w = abroad(7, hex_of("moor"));
        let offers = w.stable_offers(Trader::Outfitter);
        assert!(!offers[0].live && offers[0].note.contains("smith"));
        let mut w = in_camp(BeastKind::Horse);
        w.earn(100, &mut Vec::new());
        let offers = w.stable_offers(Trader::Outfitter);
        assert!(offers[0].live, "{offers:?}");
        w.stable_deal(StableDeal::Oats(0), &mut Vec::new());
        assert_eq!(w.stable.beasts[0].oats, 6);
        assert!(!w.beast_look(0).contains('{'));
    }
}
