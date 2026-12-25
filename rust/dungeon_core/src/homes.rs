//! The six households out in the country, away from the village: a farm, a
//! trapper's hut, an eel-catcher's house, a goat hut, a bee yard and a
//! peat-cutter's. Each stands on one hexagon of a game, always the same for
//! a seed. Its smoke is seen from the next hexagon, and whoever lives there
//! sells what they have, takes skins, gives a meal for a day's odd job and a
//! floor for the night, and tells of other places. Each would be glad of one
//! thing, and does not forget who brought it. The numbers and the plans of
//! the yards are in `data/homes.ron`, the words in `data/text/homes.ron`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::camp::{compass, silver, Lodging};
use crate::country::{map, Hex};
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::entity::{ItemId, ItemKind, Make, StructureId, StructureKind};
use crate::field::{stage_rng, SURFACE};
use crate::geom::GridPos;
use crate::ground;
use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::loot::Find;

use crate::world::{Event, World};

/// One of the households. New ones go at the end: they are saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Home {
    Farm,
    Trapper,
    Fisher,
    Shieling,
    Bees,
    Peat,
}

impl Home {
    pub const ALL: [Home; 6] = [
        Self::Farm,
        Self::Trapper,
        Self::Fisher,
        Self::Shieling,
        Self::Bees,
        Self::Peat,
    ];

    fn def(self) -> &'static HomeDef {
        &DATA.homes[self as usize]
    }

    pub fn words(self) -> &'static HomeWords {
        &WORDS.homes[&self]
    }

    /// Wide and high, in tiles, with the yard.
    pub fn size(self) -> (i32, i32) {
        let plan = &self.def().plan;
        (plan[0].len() as i32, plan.len() as i32)
    }

    /// The house alone.
    pub fn house_size(self) -> (i32, i32) {
        let plan = &self.def().plan;
        let wall = |c: char| matches!(c, '#' | 'D');
        let rows = plan.iter().filter(|r| r.contains(wall));
        let wide = rows.clone().map(|r| r.chars().filter(|c| wall(*c)).count());
        (wide.max().unwrap_or(0) as i32, rows.count() as i32)
    }
}

/// How many kinds of thing stand about the yards.
pub const THINGS: usize = 18;
/// The hen and the goat among them, which are alive.
pub const HEN: u8 = 3;
pub const GOAT: u8 = 11;

/// A piece of a household. Nothing walks through any of them but the
/// washing and the beds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HomePart {
    /// The left foot of the house, which its picture hangs on.
    House(Home),
    Wall,
    Door(Home),
    /// Whoever lives there, while they are out of doors.
    Host(Home),
    Thing(u8),
}

impl HomePart {
    pub fn name(self) -> &'static str {
        match self {
            Self::House(_) => &WORDS.house.0,
            Self::Wall => &WORDS.wall.0,
            Self::Door(_) => &WORDS.named_door.0,
            Self::Host(home) => &home.words().name,
            Self::Thing(n) => &WORDS.things[n as usize].0,
        }
    }

    pub fn examine(self) -> &'static str {
        match self {
            Self::House(_) => &WORDS.house.1,
            Self::Wall => &WORDS.wall.1,
            Self::Door(_) => &WORDS.named_door.1,
            Self::Host(home) => &home.words().look,
            Self::Thing(n) => &WORDS.things[n as usize].1,
        }
    }

    /// Whether it hides what is behind it.
    pub(crate) fn hides(self) -> bool {
        matches!(self, Self::House(_) | Self::Wall | Self::Door(_))
    }
}

/// What is settled with one of them, beside talk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HomeDeal {
    /// A row of what they sell.
    Buy(u8),
    Skins,
    Work,
    Bed,
    News,
    Ask,
    Give,
    /// Bryde's dog (`dog.rs`).
    Dog,
    /// An hour in Osk's hut of hot stones.
    Steam,
}

/// What they said last, and whether trade is being talked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HomePage {
    Welcome,
    Trade,
    Said(String),
    Sold(String),
}

/// How the looter stands with one of them. It goes with the looter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acquaintance {
    /// It is on the map, and whether they have been there.
    known: bool,
    been: bool,
    /// The turn of the first talk, and how many days they have talked on.
    met: Option<u64>,
    last: u64,
    visits: u32,
    /// The day of the last odd job, and of the last news.
    worked: Option<u64>,
    told: Option<u64>,
    asked: u8,
    friend: bool,
}

/// What a household has made of the ground it is on. It stays with the
/// ground.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Yard {
    /// The tiles trodden bare (`ground::lanes`).
    pub(crate) lanes: BTreeSet<(i32, i32)>,
    /// The day the looter last sat over the hot stones.
    steamed: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HomeDef {
    home: Home,
    ground: Vec<String>,
    far: (u64, u64),
    plan: Vec<String>,
    sells: Vec<(ItemKind, u32, u32)>,
    wants: (ItemKind, u32),
    gives: Vec<(ItemKind, u32)>,
    silver: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chore {
    turns: u32,
    stamina: i32,
}

/// An hour over hot stones: the wood it burns, how long it is, and what it
/// takes off dread.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Steam {
    wood: u32,
    turns: u32,
    calm: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HomeData {
    homes: Vec<HomeDef>,
    skins: u32,
    bed: u32,
    calm: i32,
    work: Chore,
    steam: Steam,
    late: u64,
    seen_at: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeWords {
    pub name: String,
    pub place: String,
    pub kind: String,
    smoke: String,
    told: String,
    sight: String,
    look: String,
    first: String,
    again: Vec<String>,
    friend: Vec<String>,
    night: String,
    asks: Vec<(String, String)>,
    stock: String,
    skins: String,
    chore: String,
    done: String,
    sleep: String,
    want: String,
    thanks: String,
    nothing: String,
}

impl HomeWords {
    /// What is said of it on the map.
    pub fn note(&self) -> &str {
        &self.sight
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HomeText {
    not_now: String,
    trade: String,
    buy: String,
    sell: String,
    back: String,
    work: String,
    bed: String,
    bed_free: String,
    steam: String,
    steam_said: String,
    steamed: String,
    news: String,
    need: String,
    give: String,
    leave: String,
    bought: String,
    marked: String,
    household: String,
    cairn: String,
    house: (String, String),
    wall: (String, String),
    named_door: (String, String),
    things: Vec<(String, String)>,
    homes: BTreeMap<Home, HomeWords>,
}

static DATA: LazyLock<HomeData> = LazyLock::new(|| {
    let data: HomeData =
        ron::from_str(include_str!("../../../data/homes.ron")).expect("data/homes.ron");
    let in_order = data.homes.iter().map(|d| d.home).eq(Home::ALL);
    assert!(in_order, "data/homes.ron: a row for each, in their order");
    for d in &data.homes {
        let marks = |c: char| {
            d.plan
                .iter()
                .flat_map(|r| r.chars())
                .filter(move |x| *x == c)
        };
        assert!(
            d.plan.iter().all(|r| r.len() == d.plan[0].len())
                && marks('D').count() == 1
                && marks('H').count() == 1,
            "data/homes.ron: the plan of {:?}",
            d.home
        );
    }
    data
});

static WORDS: LazyLock<HomeText> = LazyLock::new(|| {
    let source = crate::text::fill(include_str!("../../../data/text/homes.ron"));
    let words: HomeText = ron::from_str(&source).expect("data/text/homes.ron");
    assert_eq!(words.things.len(), THINGS, "data/text/homes.ron: things");
    words
});

/// What hunters bring, and nobody but the outfitter buys otherwise.
const SKINS: [ItemKind; 9] = [
    ItemKind::DeerHide,
    ItemKind::BoarHide,
    ItemKind::FoxPelt,
    ItemKind::RabbitSkin,
    ItemKind::ElkHide,
    ItemKind::Fleece,
    ItemKind::WolfPelt,
    ItemKind::BearPelt,
    ItemKind::Feathers,
];

/// Where each of them lives in a game of this seed.
pub fn homes(seed: u64) -> BTreeMap<Hex, Home> {
    let m = map();
    let cairns = crate::wild::lone_cairns(seed);
    let tombs = crate::wayside::lone_tombs(seed);
    let marks = crate::landmarks::landmarks(seed);
    let kept = crate::delves::kept_houses(seed);
    let near = m.near_camp();
    let mut rng = stage_rng(seed, "households");
    let mut found: BTreeMap<Hex, Home> = BTreeMap::new();
    for def in &DATA.homes {
        let fit = |h: &Hex, least: u64, most: u64| {
            def.ground.contains(&m.ground(*h).key)
                && m.from_camp(*h)
                    .is_some_and(|far| (least..=most).contains(&far))
                && !m.on_road(*h)
                && !m.is_place(*h)
                && !near.contains(h)
                && !cairns.contains_key(h)
                && !tombs.contains_key(h)
                && !marks.contains_key(h)
                && !kept.contains_key(h)
                && !found.contains_key(h)
        };
        let mut free: Vec<Hex> = m.hexes().filter(|h| fit(h, def.far.0, def.far.1)).collect();
        if free.is_empty() {
            free = m.hexes().filter(|h| fit(h, 0, u64::MAX)).collect();
        }
        if !free.is_empty() {
            found.insert(rng.choose(&free), def.home);
        }
    }
    found
}

/// Builds the household of a hexagon on its ground, unless it is there
/// already, and gives the tile before its door, which has to be reached.
pub(crate) fn raise(world: &mut World, seed: u64, h: Hex) -> Option<(i32, i32)> {
    let home = homes(seed).get(&h).copied()?;
    if world.bush.patch.home.is_some() {
        return None;
    }
    let (wide, high) = home.size();
    let mut rng = stage_rng(seed ^ h as u64, "a household");
    let marsh = home == Home::Fisher;
    let (x, y) = ground::seat(world, &mut rng, &[(wide, high)], marsh, |_, _| true)[0];
    // On ground that has been walked something may stand or graze there.
    for b in y - 1..=y + high {
        for a in x - 1..=x + wide {
            let there = world.levels[SURFACE].cell(a, b);
            let there = there.map_or(Vec::new(), |c| c.structures.clone());
            for s in there {
                let kind = world.structure(s).kind;
                if matches!(kind, StructureKind::Scenery(_) | StructureKind::Spot(_)) {
                    world.remove_structure(s);
                }
            }
        }
    }
    for n in 1..world.actors.len() {
        let p = world.actors[n].pos;
        let within = (x - 1..=x + wide).contains(&p.x) && (y - 1..=y + high).contains(&p.y);
        if p.level == SURFACE && within {
            world.actors[n].pos = GridPos::new(SURFACE, x + wide / 2 + n as i32 % 3, y + high + 3);
        }
    }
    let plan = &home.def().plan;
    let foot = plan.iter().rposition(|r| r.contains('D')).unwrap_or(0);
    let (mut mouth, mut host) = ((x, y), None);
    for (dy, row) in plan.iter().enumerate() {
        let left = row.find(['#', 'D']);
        for (dx, c) in row.chars().enumerate() {
            let at = GridPos::new(SURFACE, x + dx as i32, y + dy as i32);
            let part = match c {
                'D' => {
                    mouth = (at.x, at.y + 1);
                    HomePart::Door(home)
                }
                '#' if dy == foot && left == Some(dx) => HomePart::House(home),
                '#' => HomePart::Wall,
                'H' => HomePart::Host(home),
                'a'..='r' => HomePart::Thing(c as u8 - b'a'),
                _ => continue,
            };
            let id = world.spawn_structure(StructureKind::Home(part), at);
            if c == 'H' {
                host = Some(id);
            }
        }
    }
    world.bush.patch.home = Some((home, host?, false));
    ground::lanes(world, seed, h, mouth);
    Some(mouth)
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    fn home_seed(&self) -> Option<u64> {
        self.region.as_ref().map(|r| r.seed)
    }

    fn acquaintance(&mut self, home: Home) -> &mut Acquaintance {
        self.bush.living.homes.entry(home).or_default()
    }

    fn neighbour(&self, home: Home) -> Acquaintance {
        self.bush
            .living
            .homes
            .get(&home)
            .cloned()
            .unwrap_or_default()
    }

    // ---- on the map ----------------------------------------------------

    /// The households on the map, and whether the looter has been to each.
    pub fn homes_known(&self) -> Vec<(Hex, Home, bool)> {
        self.home_seed()
            .map(homes)
            .unwrap_or_default()
            .into_iter()
            .map(|(h, home)| (h, home, self.neighbour(home)))
            .filter(|(.., k)| k.known)
            .map(|(h, home, k)| (h, home, k.been))
            .collect()
    }

    /// Marks the households whose smoke can be seen from a hexagon.
    pub(crate) fn look_for_homes(&mut self, h: Hex, events: &mut Vec<Event>) {
        if Home::ALL.iter().all(|home| self.neighbour(*home).known) {
            return;
        }
        let near = map().round(h, 1);
        for (at, home) in self.home_seed().map(homes).unwrap_or_default() {
            if near.contains(&at) && !self.neighbour(home).known {
                self.acquaintance(home).known = true;
                self.country.seen.insert(at);
                say(events, &home.words().smoke);
            }
        }
    }

    // ---- on the ground -------------------------------------------------

    /// The household on the ground in hand.
    pub fn home_here(&self) -> Option<Home> {
        let down = !self.at_camp() && self.country.at.is_none() && self.in_the_wild().is_some();
        self.bush.patch.home.map(|(home, ..)| home).filter(|_| down)
    }

    /// Whether its people have gone in for the night.
    pub fn home_shut(&self) -> bool {
        turn_of_day(self.turn()) >= DAY_TURNS + DATA.late
    }

    /// Whether a light burns behind the shutters.
    pub fn home_lit(&self) -> bool {
        (DAY_TURNS..DAY_TURNS + NIGHT_TURNS * 3 / 5).contains(&turn_of_day(self.turn()))
    }

    fn home_door(&self) -> Option<GridPos> {
        self.structures().find_map(|(_, s)| match s.kind {
            StructureKind::Home(HomePart::Door(_)) => Some(s.pos),
            _ => None,
        })
    }

    /// Where the light from its door falls in the evening.
    pub(crate) fn home_light(&self) -> Option<GridPos> {
        self.home_here().filter(|_| self.home_lit())?;
        Some(self.home_door()?.offset(0, 1))
    }

    /// After every action on the open country: the looter comes upon the
    /// house, and whoever lives there goes in at night and out by day.
    pub(crate) fn home_turn(&mut self, events: &mut Vec<Event>) {
        let (Some(home), Some((_, host, seen))) = (self.home_here(), self.bush.patch.home) else {
            return;
        };
        let (at, here) = (self.structure(host).pos, self.player().pos);
        if !seen && at.distance(here) <= DATA.seen_at && self.is_visible(at) {
            self.bush.patch.home = Some((home, host, true));
            say(events, &home.words().sight);
            let k = self.acquaintance(home);
            (k.known, k.been) = (true, true);
        }
        let inside = self.home_shut();
        // Nobody comes out of the door onto somebody's feet.
        let taken = self.actor_at(at).is_some();
        if self.structure(host).gone != inside && (inside || !taken) {
            self.structures[host.0 as usize].gone = inside;
        }
    }

    /// The household whose owner or door is beside the looter.
    fn home_beside(&self) -> Option<Home> {
        let here = self.player().pos;
        self.home_here()?;
        self.levels[SURFACE].cell(here.x, here.y)?;
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| here.offset(dx, dy)))
            .filter_map(|p| self.levels.get(p.level)?.cell(p.x, p.y))
            .flat_map(|c| &c.structures)
            .find_map(|s| self.home_talks(*s))
    }

    /// Whose door or self a structure is, if they can be talked to there.
    pub(crate) fn home_talks(&self, s: StructureId) -> Option<Home> {
        let st = self.structure(s);
        match st.kind {
            _ if st.gone => None,
            StructureKind::Home(HomePart::Host(home) | HomePart::Door(home)) => Some(home),
            _ => None,
        }
    }

    pub(crate) fn talk_at_home(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(home) = self.home_beside() else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        if let Some(hunter) = self.hunter_in_view() {
            let who = self.actor_name(hunter);
            say(events, &WORDS.not_now.replace("{who}", who));
            return cost::FREE;
        }
        let (turn, day) = (self.turn(), self.today());
        let k = self.acquaintance(home);
        (k.known, k.been) = (true, true);
        k.met.get_or_insert(turn);
        if k.visits == 0 || k.last != day {
            k.visits += 1;
            k.last = day;
        }
        events.push(Event::Dialogue(Topic::Home(HomePage::Welcome)));
        cost::FREE
    }

    fn home_line(&self, home: Home) -> &'static str {
        let (t, k) = (home.words(), self.neighbour(home));
        if k.visits <= 1 {
            return &t.first;
        }
        if self.home_shut() {
            return &t.night;
        }
        let n = k.visits as usize;
        if k.friend && !n.is_multiple_of(3) {
            &t.friend[n % t.friend.len()]
        } else {
            &t.again[n % t.again.len()]
        }
    }

    /// The skins and feathers they would be paid for: all of them, but for
    /// what the household has asked to be brought.
    fn skins_to_sell(&self) -> Vec<ItemId> {
        let asked = self.home_here().and_then(|home| {
            let k = self.neighbour(home);
            (k.asked > 0 && !k.friend).then_some(home.def().wants)
        });
        let mut kept = 0;
        let mut all = self.carried_items();
        all.retain(|i| {
            let kind = self.item(*i).kind;
            if asked.is_some_and(|(wanted, count)| wanted == kind && kept < count) {
                kept += 1;
                return false;
            }
            SKINS.contains(&kind)
        });
        all
    }

    fn skins_bid(&self) -> u32 {
        let worth: u32 = self
            .skins_to_sell()
            .into_iter()
            .map(|i| self.item(i).value())
            .sum();
        worth * DATA.skins / 100
    }

    pub(crate) fn home_page(&self, page: &HomePage) -> Option<Dialogue> {
        let home = self.home_beside()?;
        let (w, t, k, def) = (&*WORDS, home.words(), self.neighbour(home), home.def());
        let (line, trade) = match page {
            HomePage::Welcome => (self.home_line(home).to_string(), false),
            HomePage::Trade => (t.stock.clone(), true),
            HomePage::Said(line) => (line.clone(), false),
            HomePage::Sold(line) => (line.clone(), true),
        };
        let mut replies: Vec<Reply> = Vec::new();
        let mut add = |words: String, next: Next| {
            replies.push(Reply {
                words,
                check: None,
                next,
            });
        };
        let act = |deal| Next::Act(Action::Home(deal));
        let or_not = |can: bool, deal| if can { act(deal) } else { Next::Unavailable };
        let funds = self.purse();
        if trade {
            for (n, &(kind, count, price)) in def.sells.iter().enumerate() {
                let words = w
                    .buy
                    .replace("{item}", &kind.counted(count))
                    .replace("{silver}", &in_silver(price));
                add(words, or_not(funds >= price, HomeDeal::Buy(n as u8)));
            }
            let bid = self.skins_bid();
            if bid > 0 {
                let words = w.sell.replace("{silver}", &in_silver(bid));
                add(words, act(HomeDeal::Skins));
            }
            add(w.back.clone(), Next::Page(Topic::Home(HomePage::Welcome)));
        } else {
            add(w.trade.clone(), Next::Page(Topic::Home(HomePage::Trade)));
            let (kind, count) = def.wants;
            if !k.friend && k.asked > 0 && self.carried_count(kind) >= count {
                let words = w.give.replace("{item}", &kind.counted(count));
                add(words, act(HomeDeal::Give));
            }
            if !self.home_shut() && k.worked != Some(self.today()) {
                add(w.work.clone(), act(HomeDeal::Work));
            }
            // Osk's stones want wood, whoever it is that sits by them.
            let wood = self.carried_count(ItemKind::Firewood) >= DATA.steam.wood;
            if home == Home::Trapper && !self.home_shut() && self.yard.steamed != Some(self.today())
            {
                let words = w.steam.replace("{wood}", &DATA.steam.wood.to_string());
                add(words, or_not(wood, HomeDeal::Steam));
            }
            if k.friend {
                add(w.bed_free.clone(), act(HomeDeal::Bed));
            } else {
                let words = w.bed.replace("{silver}", &in_silver(DATA.bed));
                add(words, or_not(funds >= DATA.bed, HomeDeal::Bed));
            }
            if k.told != Some(self.today()) {
                add(w.news.clone(), act(HomeDeal::News));
            }
            if let Some((question, _)) = self.home_question(home) {
                add(question.to_string(), act(HomeDeal::Ask));
            }
            let dog = self.dog_offer(k.friend).filter(|_| home == Home::Shieling);
            if let Some((words, price)) = dog.filter(|_| !self.home_shut()) {
                add(words, or_not(funds >= price, HomeDeal::Dog));
            }
            add(w.leave.clone(), Next::Leave);
        }
        Some(Dialogue {
            name: t.name.clone(),
            place: t.place.clone(),
            portrait: Portrait::Home(home),
            line,
            replies,
            detail: String::new(),
        })
    }

    /// The next thing to ask of them: what they would be glad of comes
    /// after the first of the others.
    fn home_question(&self, home: Home) -> Option<(&'static str, &'static str)> {
        let (t, asked) = (home.words(), self.neighbour(home).asked as usize);
        let pair = |n: usize| t.asks.get(n).map(|(q, a)| (q.as_str(), a.as_str()));
        match asked {
            0 => Some((&WORDS.need, &t.want)),
            n => pair(n - 1),
        }
    }

    /// Settles what was said on a page of theirs.
    pub(crate) fn home_deal(&mut self, deal: HomeDeal, events: &mut Vec<Event>) -> u32 {
        let topic = |page| Event::Dialogue(Topic::Home(page));
        let Some(home) = self
            .home_beside()
            .filter(|_| self.hunter_in_view().is_none())
        else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        // Only what the page offers can be had.
        let trade = matches!(deal, HomeDeal::Buy(_) | HomeDeal::Skins);
        let page = if trade {
            HomePage::Trade
        } else {
            HomePage::Welcome
        };
        let offered = self.home_page(&page).is_some_and(|d| {
            let wanted = Next::Act(Action::Home(deal));
            d.replies.iter().any(|r| r.next == wanted)
        });
        if !offered {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        let (w, t, def) = (&*WORDS, home.words(), home.def());
        let today = self.today();
        match deal {
            HomeDeal::Buy(n) => {
                let (kind, count, price) = def.sells[n as usize];
                self.pay(price, events);
                events.push(Event::Paid);
                self.home_hands(kind, count, events);
                let mut line = w.bought.replace("{item}", &kind.counted(count));
                if let Some(first) = line.get_mut(0..1) {
                    first.make_ascii_uppercase();
                }
                events.push(topic(HomePage::Sold(line)));
                cost::STEP
            }
            HomeDeal::Skins => {
                let bid = self.skins_bid();
                for id in self.skins_to_sell() {
                    self.destroy_item(id);
                }
                self.earn(bid, events);
                events.push(Event::Paid);
                events.push(topic(HomePage::Sold(t.skins.clone())));
                cost::STEP
            }
            HomeDeal::Work => {
                self.acquaintance(home).worked = Some(today);
                let p = self.player_mut();
                p.stamina = (p.stamina - DATA.work.stamina).max(0);
                self.warm_up();
                self.enjoy_meal();
                say(events, &format!("\"{}\"", t.chore));
                say(events, &t.done);
                DATA.work.turns * cost::STEP
            }
            HomeDeal::Bed => {
                if !self.neighbour(home).friend {
                    self.pay(DATA.bed, events);
                    events.push(Event::Paid);
                }
                self.enjoy_lodging(Lodging::Bed);
                self.warm_up();
                self.sleep(1, events);
                if self.over.is_some() {
                    return cost::FREE;
                }
                self.breakfast();
                let watched = self.whisperer().is_some();
                let p = self.player_mut();
                p.stamina = p.stamina_max();
                if !watched {
                    p.dread = (p.dread - DATA.calm).max(0);
                }
                say(events, &t.sleep);
                self.home_turn(events);
                cost::FREE
            }
            HomeDeal::News => {
                self.acquaintance(home).told = Some(today);
                let line = self.news_from(home);
                events.push(topic(HomePage::Said(line)));
                cost::STEP
            }
            HomeDeal::Ask => {
                let answer = self.home_question(home).map_or("", |(_, a)| a);
                self.acquaintance(home).asked += 1;
                events.push(topic(HomePage::Said(answer.into())));
                cost::STEP
            }
            HomeDeal::Dog => {
                let friend = self.neighbour(home).friend;
                let price = self.dog_offer(friend).map_or(0, |(_, price)| price);
                if price > 0 {
                    self.pay(price, events);
                    events.push(Event::Paid);
                }
                let line = self.take_dog(events);
                events.push(topic(HomePage::Said(line.into())));
                cost::STEP
            }
            HomeDeal::Steam => {
                self.yard.steamed = Some(today);
                self.spend(ItemKind::Firewood, DATA.steam.wood);
                self.warm_up();
                self.change_mood(1);
                let watched = self.whisperer().is_some();
                let p = self.player_mut();
                p.stamina = p.stamina_max();
                if !watched {
                    p.dread = (p.dread - DATA.steam.calm).max(0);
                }
                say(events, &w.steam_said);
                say(events, &w.steamed);
                DATA.steam.turns * cost::STEP
            }
            HomeDeal::Give => {
                let (kind, count) = def.wants;
                self.spend(kind, count);
                self.acquaintance(home).friend = true;
                for &(kind, count) in &def.gives {
                    self.home_hands(kind, count, events);
                }
                if def.silver > 0 {
                    self.earn(def.silver * 10, events);
                }
                events.push(Event::Paid);
                events.push(topic(HomePage::Said(t.thanks.clone())));
                cost::STEP
            }
        }
    }

    /// By their fire nobody stays cold.
    fn warm_up(&mut self) {
        self.bush.living.cold = self.bush.living.cold.min(0);
        self.refresh_cold();
    }

    /// Hands over so many of a kind, those that come by the bundle in one.
    fn home_hands(&mut self, kind: ItemKind, count: u32, events: &mut Vec<Event>) {
        match kind {
            ItemKind::Arrows => {
                let find = Find {
                    count,
                    ..Find::plain(kind)
                };
                self.hand(find, events);
            }
            ItemKind::ArmRing => {
                let mut find = Find::plain(kind);
                find.make = Some(Make::Bronze);
                self.hand(find, events);
            }
            _ => {
                self.hand_some(kind, count, events);
            }
        }
    }

    /// Something they know of that the looter does not, and it is marked:
    /// the next household, a place of the old people, or a cairn.
    fn news_from(&mut self, home: Home) -> String {
        let (w, m) = (&*WORDS, map());
        let Some((seed, here)) = self.home_seed().zip(self.hexagon()) else {
            return home.words().nothing.clone();
        };
        let way = |to: Hex| {
            let ((q, r), (a, b)) = (m.place(to), m.place(here));
            let way = compass(q - a, 2 * (r - b) + (q & 1) - (a & 1));
            let far = m.route(here, to).map_or(0, |(_, turns)| turns);
            (way, crate::road::duration(far))
        };
        let next = homes(seed)
            .into_iter()
            .filter(|(_, other)| !self.neighbour(*other).known)
            .min_by_key(|(h, _)| (m.route(here, *h).map(|(_, t)| t), *h));
        if let Some((h, other)) = next {
            self.acquaintance(other).known = true;
            self.country.seen.insert(h);
            let (way, far) = way(h);
            let line = w
                .household
                .replace("{told}", &other.words().told)
                .replace("{way}", way)
                .replace("{far}", &far);
            return format!("{line} {}", w.marked);
        }
        if let Some(place) = self.hear_of_place() {
            return format!("{place} {}", w.marked);
        }
        if let Some((h, _)) = self.unheard_cairn() {
            self.wild.roam.cairns.insert(h);
            self.country.seen.insert(h);
            let (way, far) = way(h);
            let line = w.cairn.replace("{way}", way).replace("{far}", &far);
            return format!("{line} {}", w.marked);
        }
        home.words().nothing.clone()
    }

    // ---- for the test scripts ------------------------------------------

    /// A name puts the looter on its hexagon of the map; "door" before the
    /// door of the household in hand; "night", "noon" and the others wait for them;
    /// "goods" is what the household would be glad of, and some skins.
    #[doc(hidden)]
    pub fn qa_home(&mut self, what: &str) {
        let all = self.home_seed().map(homes).unwrap_or_default();
        let named = all
            .into_iter()
            .find(|(_, home)| format!("{home:?}").eq_ignore_ascii_case(what));
        if let Some((h, _)) = named {
            if self.wild.ground.is_none() {
                self.country.at = Some(h);
                self.set_on_trail(true);
                self.look_round(h, &mut Vec::new());
            }
            return;
        }
        let Some(home) = self.home_here() else {
            return;
        };
        let day = DAY_TURNS + NIGHT_TURNS;
        let until = |to: u64| (to + day - turn_of_day(self.turn())) % day;
        match what {
            "door" => {
                self.qa_home_door();
            }
            "night" | "dusk" | "morning" | "noon" => {
                let wait = until(match what {
                    "night" => DAY_TURNS + DATA.late + 1,
                    "dusk" => DAY_TURNS + 20,
                    "noon" => DAY_TURNS / 2,
                    _ => 300,
                });
                self.skip(wait, &mut Vec::new());
                self.home_turn(&mut Vec::new());
                self.refresh_sight();
            }
            "goods" => {
                let (kind, count) = home.def().wants;
                self.hand_some(kind, count, &mut Vec::new());
                self.hand_some(ItemKind::RabbitSkin, 2, &mut Vec::new());
                self.earn(300, &mut Vec::new());
            }
            _ => {}
        }
    }

    /// Stands the looter before the door of the household in hand.
    fn qa_home_door(&mut self) -> bool {
        let door = self.home_door();
        let Some(at) = door.filter(|_| self.home_here().is_some()) else {
            return false;
        };
        self.player_mut().pos = at.offset(0, 1);
        self.refresh_sight();
        true
    }

    /// What the looter is to each of them, for the test scripts.
    pub fn homes_line(&self) -> String {
        let line = |home: Home| {
            let k = self.neighbour(home);
            format!(
                "{home:?} known {} been {} visits {} friend {}",
                k.known, k.been, k.visits, k.friend
            )
        };
        Home::ALL.map(line).join("; ")
    }
}

/// "3 silver", "1.5 silver".
fn in_silver(tenths: u32) -> String {
    format!("{} silver", silver(tenths))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bushcraft::tests::later;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::Interaction;
    use crate::Dir8;

    /// Before the door of one of them, in the morning.
    fn at(home: Home) -> World {
        let h = homes(7).into_iter().find(|(_, x)| *x == home).unwrap().0;
        let mut w = abroad(7, h);
        w.no_wandering = true;
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        assert!(w.qa_home_door(), "{home:?}");
        w
    }

    fn talk(w: &mut World) -> Dialogue {
        let here = w.player().pos;
        let door = here.offset(0, -1);
        let (target, act) = w
            .interactions_at(door)
            .into_iter()
            .find(|(_, i)| *i == Interaction::Talk)
            .unwrap();
        w.perform(Action::Interact(target, act));
        w.dialogue(&Topic::Home(HomePage::Welcome)).unwrap()
    }

    fn does(w: &mut World, deal: HomeDeal) -> (Vec<Event>, Option<Dialogue>) {
        let events = w.perform(Action::Home(deal));
        let page = events.iter().find_map(|e| match e {
            Event::Dialogue(topic) => w.dialogue(topic),
            _ => None,
        });
        (events, page)
    }

    fn offers(d: &Dialogue, deal: HomeDeal) -> bool {
        let next = Next::Act(Action::Home(deal));
        d.replies.iter().any(|r| r.next == next)
    }

    #[test]
    fn each_has_its_own_hexagon_words_and_a_fair_price() {
        for seed in [1, 7, 42, 1234] {
            let all = homes(seed);
            assert_eq!(all.len(), Home::ALL.len(), "seed {seed}");
            for (h, home) in &all {
                assert!(home.def().ground.contains(&map().ground(*h).key));
            }
        }
        for home in Home::ALL {
            let (t, d) = (home.words(), home.def());
            assert!(!t.again.is_empty() && !t.friend.is_empty() && t.asks.len() == 3);
            assert!(t.asks.iter().all(|(q, _)| q.len() <= 84));
            assert!(d.sells.len() <= 4);
            for &(kind, count, price) in &d.sells {
                let worth = match kind {
                    ItemKind::Arrows => kind.def().price * 10 * count / 20,
                    _ => kind.def().price * 10 * count,
                };
                assert!(price >= worth, "{kind:?} for {price}, worth {worth}");
            }
        }
        assert!(DATA.skins < 100);
    }

    #[test]
    fn an_hour_over_the_stones_wants_wood_and_does_good_once_a_day() {
        let mut w = at(Home::Trapper);
        w.qa_home("door");
        talk(&mut w);
        assert!(does(&mut w, HomeDeal::Steam).0.contains(&Event::Blocked));
        w.hand_some(ItemKind::Firewood, 5, &mut Vec::new());
        w.player_mut().dread = 5;
        w.player_mut().stamina = 1;
        w.qa_cold(1);
        let turn = w.turn();
        does(&mut w, HomeDeal::Steam);
        // An hour in the open country takes a little off by itself.
        assert!((1..=5 - DATA.steam.calm).contains(&w.player().dread));
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert!(!w.is_cold());
        assert_eq!(w.carried_count(ItemKind::Firewood), 5 - DATA.steam.wood);
        assert!(w.turn() >= turn + u64::from(DATA.steam.turns));
        w.hand_some(ItemKind::Firewood, 5, &mut Vec::new());
        assert!(does(&mut w, HomeDeal::Steam).0.contains(&Event::Blocked));
    }

    #[test]
    fn a_path_is_trodden_from_every_door() {
        for home in Home::ALL {
            let w = at(home);
            let door = w
                .structures()
                .find(|(_, s)| s.kind == StructureKind::Home(HomePart::Door(home)))
                .map(|(_, s)| s.pos.offset(0, 1))
                .unwrap();
            assert!(w.on_game_trail(door), "{home:?}");
            let (mut trod, mut next) = (vec![door], 0);
            while next < trod.len() {
                for d in Dir8::ALL {
                    let p = trod[next].offset(d.delta().0, d.delta().1);
                    if w.yard.lanes.contains(&(p.x, p.y)) && !trod.contains(&p) {
                        trod.push(p);
                    }
                }
                next += 1;
            }
            assert!(trod.len() >= 40, "{home:?}: {} tiles", trod.len());
            let open = |(x, y): &(i32, i32)| w.levels[SURFACE].tile(*x, *y).is_walkable();
            assert!(w.yard.lanes.iter().all(open));
        }
    }

    #[test]
    fn the_house_stands_its_owner_is_out_by_day_and_in_by_night() {
        for home in Home::ALL {
            let mut w = at(home);
            assert_eq!(w.home_here(), Some(home));
            let (_, host, _) = w.bush.patch.home.unwrap();
            assert!(!w.structure(host).gone && w.structure(host).blocks_movement());
            let here = w.player().pos;
            assert!(w.creature_can_enter(here.offset(0, 1)) || w.free_near(here, 2).is_some());
            let d = talk(&mut w);
            assert_eq!(d.line, home.words().first, "{home:?}");
            assert!(d.replies.len() <= 9);
            w.time += (DAY_TURNS + DATA.late) * crate::schedule::TURN;
            w.home_turn(&mut Vec::new());
            assert!(w.home_shut() && w.structure(host).gone);
            assert_eq!(
                w.home_beside(),
                Some(home),
                "the door can still be knocked at"
            );
        }
    }

    #[test]
    fn they_sell_and_take_skins_and_never_for_nothing() {
        let mut w = at(Home::Trapper);
        w.earn(200, &mut Vec::new());
        talk(&mut w);
        let (purse, had) = (w.purse(), w.carried_count(ItemKind::Snare));
        let (_, page) = does(&mut w, HomeDeal::Buy(1));
        assert!(offers(&page.unwrap(), HomeDeal::Buy(1)));
        assert_eq!(w.purse(), purse - 25);
        assert_eq!(w.carried_count(ItemKind::Snare), had + 1);
        assert!(does(&mut w, HomeDeal::Skins).0.contains(&Event::Blocked));
        w.hand_some(ItemKind::RabbitSkin, 1, &mut Vec::new());
        w.hand_some(ItemKind::FoxPelt, 1, &mut Vec::new());
        let bid = w.skins_bid();
        assert!(bid > 0);
        let purse = w.purse();
        does(&mut w, HomeDeal::Skins);
        assert_eq!((w.purse(), w.skins_bid()), (purse + bid, 0));
    }

    #[test]
    fn a_day_s_work_is_a_meal_once_and_a_good_turn_a_bed_for_good() {
        let mut w = at(Home::Bees);
        talk(&mut w);
        let turn = w.turn();
        does(&mut w, HomeDeal::Work);
        assert!(w.turn() >= turn + u64::from(DATA.work.turns));
        assert!(does(&mut w, HomeDeal::Work).0.contains(&Event::Blocked));

        // Nothing is given before it was asked for.
        w.hand_some(ItemKind::Mushrooms, 4, &mut Vec::new());
        assert!(does(&mut w, HomeDeal::Give).0.contains(&Event::Blocked));
        let (_, page) = does(&mut w, HomeDeal::Ask);
        let page = page.unwrap();
        assert_eq!(page.line, Home::Bees.words().want);
        assert!(offers(&page, HomeDeal::Give));
        let salve = w.carried_count(ItemKind::WoundSalve);
        does(&mut w, HomeDeal::Give);
        assert_eq!(w.carried_count(ItemKind::Mushrooms), 0);
        assert!(w.carried_count(ItemKind::WoundSalve) > salve);
        assert!(does(&mut w, HomeDeal::Give).0.contains(&Event::Blocked));

        let (purse, day) = (w.purse(), w.today());
        does(&mut w, HomeDeal::Bed);
        assert_eq!((w.purse(), w.today()), (purse, day + 1));
        assert_eq!(w.player().stamina, w.player().stamina_max());
        talk(&mut w);
        assert_eq!(w.neighbour(Home::Bees).visits, 2);
        does(&mut w, HomeDeal::Work);
    }

    #[test]
    fn they_tell_of_one_another_and_of_other_places_once_a_day() {
        let mut w = at(Home::Shieling);
        talk(&mut w);
        let known = |w: &World| w.homes_known().len();
        let before = known(&w);
        for day in 0..8 {
            let (_, page) = does(&mut w, HomeDeal::News);
            assert!(!page.unwrap().line.is_empty());
            assert!(does(&mut w, HomeDeal::News).0.contains(&Event::Blocked));
            if day == 0 {
                assert_eq!(known(&w), before + 1);
            }
            later(&mut w, DAY_TURNS + NIGHT_TURNS);
        }
        assert_eq!(known(&w), Home::ALL.len());
        let mut asked = 0;
        while let (_, Some(page)) = does(&mut w, HomeDeal::Ask) {
            asked += 1;
            assert!(!page.line.is_empty() && asked < 9);
        }
        assert_eq!(asked, 4);
    }

    #[test]
    fn their_smoke_is_seen_from_the_next_hexagon() {
        let m = map();
        let (h, home) = homes(7).into_iter().next().unwrap();
        let beside = m.beside(h).into_iter().next().unwrap();
        let mut w = abroad(7, beside);
        w.bush.living.homes.clear();
        let mut events = Vec::new();
        w.look_for_homes(beside, &mut events);
        assert!(w.homes_known().contains(&(h, home, false)));
        assert!(events.contains(&Event::Message(home.words().smoke.clone())));
        events.clear();
        w.look_for_homes(beside, &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn nobody_talks_with_a_wolf_at_the_door() {
        let mut w = at(Home::Farm);
        let near = w.free_near(w.player().pos.offset(0, 3), 2).unwrap();
        let wolf = w.spawn_actor(crate::actor::ActorKind::Wolf, near).unwrap();
        w.actors[wolf.0 as usize].mind.state = crate::ai::State::Hunting;
        w.refresh_sight();
        assert!(w.hunter_in_view().is_some());
        let mut events = Vec::new();
        w.talk_at_home(&mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::Dialogue(_))));
        assert!(!w.neighbour(Home::Farm).friend && w.neighbour(Home::Farm).visits == 0);
    }
}
