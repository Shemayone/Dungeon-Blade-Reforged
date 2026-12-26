//! A greedy looter who plays a whole campaign by the rules, for the
//! balance run of part 14f.
//!
//! The looter knows the map (nobody here is learning it) but nothing
//! else: every step, every break-in, every lid and every sale goes
//! through [`World::perform`] as a player's would, so what comes home is
//! what the rules give. In camp the looter is set beside whoever they
//! deal with, since a walk across the camp costs nothing that matters.
//!
//! An expedition: buy what is short, sleep to dawn, walk the trail, go to
//! the nearest mound nobody has opened, break in, take the dearest
//! things in reach until the pack is full, the light is low, the day is
//! ending or the looter is hurt, then home, sell, and pay a trainer in
//! camp with what is left over. When the hauls of a field flatten, buy
//! the way to the next field from the old diggers and go there.

use std::collections::{HashSet, VecDeque};

use crate::action::{Action, ItemDest};
use crate::background::Background;
use crate::camp::{Deal, Lodging, Rating, Trader};
use crate::entity::{ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::faction::Approach;
use crate::gen::MoundState;
use crate::geom::{Dir8, GridPos};
use crate::region::MemoryShelf;
use crate::rules::{Attribute, Skill};
use crate::talk::Who;
use crate::task::Job;
use crate::trainer::Teacher;
use crate::world::{Interaction, InteractionTarget, World};
use crate::wound::Severity;

/// One expedition, as it came out.
#[derive(Debug, Clone, Default)]
pub struct Trip {
    /// The field it went to, and its ring.
    pub slot: usize,
    pub ring: u8,
    /// The deepest tier of what was opened.
    pub tier: u8,
    /// Silver brought home: coin and the fence's price of the rest.
    pub haul: u32,
    /// Silver spent in camp before it: kit, food, beds, the bonesetter.
    pub costs: u32,
    /// Lessons bought with it afterwards.
    pub lessons: u32,
    /// Mounds broken into, and burials gone through.
    pub mounds: u32,
    pub burials: u32,
    /// Whether the looter came home on their feet.
    pub home: bool,
    /// Why the looter turned for home.
    pub why: &'static str,
}

/// A whole campaign.
#[derive(Debug, Clone, Default)]
pub struct Campaign {
    pub trips: Vec<Trip>,
    /// Each looter who died: the expedition it happened on, from 1, and
    /// how. The next looter carries on in the same world.
    pub deaths: Vec<(usize, String)>,
    /// What happened, a line an event worth telling.
    pub log: Vec<String>,
    /// Why the campaign stopped before its last expedition, if it did.
    pub stalled: Option<String>,
}

impl Campaign {
    /// Trips of a tier, by the deepest burial each opened.
    pub fn of_tier(&self, tier: u8) -> Vec<&Trip> {
        self.trips.iter().filter(|t| t.tier == tier).collect()
    }
}

/// Things the looter keeps rather than sells.
fn kit(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Torch
            | ItemKind::Pickaxe
            | ItemKind::Shovel
            | ItemKind::Crowbar
            | ItemKind::Rope
            | ItemKind::Bandage
            | ItemKind::Rations
            | ItemKind::Waterskin
            | ItemKind::Bag
            | ItemKind::Coins
    )
}

/// Whether a find pays for the room it takes: coin always, the rest
/// at two silver a stone or better.
fn worth_carrying(w: &World, item: ItemId) -> bool {
    let it = w.item(item);
    if it.kind == ItemKind::Coins {
        return true;
    }
    // Once the load tells, only the dear things are worth it.
    let rate = if w.is_loaded() { 5 } else { 2 };
    !kit(it.kind) && it.value() >= rate * it.weight().max(1)
}

/// Whether a kind is a weapon for the main hand.
fn is_weapon(kind: ItemKind) -> bool {
    kind.equip_slots().first() == Some(&crate::entity::EquipSlot::MainHand)
        && !matches!(
            kind,
            ItemKind::Torch | ItemKind::Pickaxe | ItemKind::Shovel | ItemKind::Crowbar
        )
}

/// Whether the looter has a weapon in hand.
fn armed(w: &World) -> bool {
    w.player().equipment[crate::entity::EquipSlot::MainHand.index()]
        .is_some_and(|i| is_weapon(w.item(i).kind))
}

/// The ratings a looter of each background raises, in order.
fn raises(background: Background) -> Vec<Rating> {
    use Attribute as A;
    use Skill as S;
    let mut out = vec![
        Rating::Skill(S::Melee),
        Rating::Skill(S::Toil),
        Rating::Skill(S::Stamina),
        Rating::Attribute(A::Endurance),
        Rating::Skill(S::Dodge),
        Rating::Skill(S::Detection),
        Rating::Attribute(A::Strength),
        Rating::Skill(S::Packing),
        Rating::Skill(S::Might),
        Rating::Attribute(A::Agility),
        Rating::Skill(S::Healing),
    ];
    if matches!(background, Background::Thief | Background::Ranger) {
        out.insert(0, Rating::Skill(S::Stealth));
    }
    out
}

/// The most expeditions one campaign plays before it stops.
pub const MOST_TRIPS: usize = 60;

/// Plays a campaign of up to `trips` expeditions on a new region of
/// `seed` with a looter of `background`.
pub fn play(seed: u64, background: Background, trips: usize) -> Campaign {
    let mut w = World::new_region_game(
        seed,
        "Greedy",
        background.character(),
        Some(background),
        &mut |_| {},
    );
    w.start_at_camp(background.silver());
    let mut bot = Bot::new(&w, background);
    for _ in 0..trips.min(MOST_TRIPS) {
        bot.move_on(&mut w);
        let costs = bot.make_ready(&mut w);
        let mut trip = bot.expedition(&mut w);
        trip.costs = costs;
        if w.over.is_some() {
            let cause = w.over.as_ref().map(|o| o.cause.clone()).unwrap_or_default();
            bot.out
                .deaths
                .push((bot.out.trips.len() + 1, cause.clone()));
            bot.say(format!("trip {}: died, {cause}", bot.out.trips.len() + 1));
            bot.out.trips.push(trip);
            let name = format!("Greedy the {}", bot.out.deaths.len() + 1);
            w.next_looter(&name, background.character(), Some(background));
            if w.over.is_some() {
                break;
            }
            bot.own = w.carried_items().into_iter().collect();
            continue;
        }
        let before = w.funds();
        bot.sell(&mut w);
        trip.haul += w.funds().saturating_sub(before) / 10;
        trip.lessons = bot.learn(&mut w);
        bot.out.log.push(format!(
            "trip {}: field {} ring {} tier {}, {} mounds {} burials, haul {}, costs {}, {} lessons, {}",
            bot.out.trips.len() + 1,
            trip.slot,
            trip.ring,
            trip.tier,
            trip.mounds,
            trip.burials,
            trip.haul,
            trip.costs,
            trip.lessons,
            trip.why
        ));
        bot.out.trips.push(trip);
        // Three expeditions in a row that opened nothing: the looter
        // cannot go on.
        let idle = bot
            .out
            .trips
            .iter()
            .rev()
            .take(3)
            .filter(|t| t.mounds == 0)
            .count();
        if bot.out.trips.len() >= 3 && idle == 3 {
            bot.out.stalled = Some(format!(
                "{} at {:?}, {} silver",
                bot.out.trips.last().map_or("", |t| t.why),
                w.player().pos,
                w.funds() / 10
            ));
            break;
        }
    }
    bot.out
}

struct Bot {
    background: Background,
    shelf: MemoryShelf,
    out: Campaign,
    /// Things given up on this field: (level, x, y).
    tried: HashSet<GridPos>,
    /// Actions taken this expedition, against a looter who loops.
    acts: u32,
    /// What the looter set out with or bought: never sold.
    own: HashSet<ItemId>,
    /// Serious wounds and all wounds when the looter left camp.
    set_out_with: (usize, usize),
}

/// Whether a living foe stands beside the looter.
fn foe_beside(w: &World) -> bool {
    let here = w.player().pos;
    w.actors().any(|(id, a)| {
        id.0 != 0
            && a.alive
            && a.pos.level == here.level
            && a.pos.is_adjacent(here)
            && a.kind.stats().is_some()
            && w.hand_of(id).is_none()
    })
}

/// Silver the looter never drinks.
const KEEP_BACK: u32 = 100;

/// The most actions one expedition may take before it is called off.
const MOST_ACTS: u32 = 30_000;

impl Bot {
    fn new(w: &World, background: Background) -> Self {
        Self {
            background,
            shelf: MemoryShelf::default(),
            out: Campaign::default(),
            tried: HashSet::new(),
            acts: 0,
            own: w.carried_items().into_iter().collect(),
            set_out_with: (0, 0),
        }
    }

    fn say(&mut self, line: String) {
        if std::env::var_os("CAMPAIGN_TRACE").is_some() {
            eprintln!("{line}");
        }
        self.out.log.push(line);
    }

    /// One action, counted.
    fn act(&mut self, w: &mut World, action: Action) -> Vec<crate::world::Event> {
        self.acts += 1;
        if self.acts > MOST_ACTS {
            return Vec::new();
        }
        if self.acts == MOST_ACTS && std::env::var_os("CAMPAIGN_TRACE").is_some() {
            eprintln!(
                "    spent on {action:?} at {:?} task {:?}",
                w.player().pos,
                w.task()
            );
        }
        let events = w.perform(action);
        if std::env::var("CAMPAIGN_TRACE").is_ok_and(|v| v == "2") {
            for e in &events {
                if let crate::world::Event::Message(m) = e {
                    eprintln!("      [{:?} st {}] {m}", action, w.player().stamina);
                }
            }
        }
        // Words with a gang: pay what is asked, or answer those who hold a
        // passage and would only ask again, or go on past. Who has nothing
        // for a toll refuses it.
        if !matches!(action, Action::Parley(_)) && w.parley().is_some() {
            let offers = w.parley_offers();
            let pick = [
                Approach::Pay,
                Approach::Talk,
                Approach::Leave,
                Approach::Refuse,
            ]
            .into_iter()
            .find(|a| offers.iter().any(|o| o.approach == *a && o.live));
            if let Some(a) = pick {
                self.act(w, Action::Parley(a));
            }
        }
        events
    }

    /// Whether the expedition has run out of actions.
    fn spent(&self) -> bool {
        self.acts > MOST_ACTS
    }

    // ---- camp -------------------------------------------------------------

    /// Sets the looter beside one of the camp's people.
    fn stand_by(&mut self, w: &mut World, trader: Trader) -> bool {
        if !w.at_camp() {
            return false;
        }
        if w.person_in_reach(trader) {
            return true;
        }
        let Some(level) = w.camp.level else {
            return false;
        };
        let spots: Vec<GridPos> = w
            .structures()
            .filter(|(_, s)| s.pos.level == level && !s.gone)
            .filter(|(_, s)| s.kind == StructureKind::CampFolk(trader))
            .flat_map(|(_, s)| Dir8::ALL.map(|d| s.pos.offset(d.delta().0, d.delta().1)))
            .collect();
        // A trader behind a counter is reached from the cells round it.
        let l = &w.levels[level];
        let tables: Vec<GridPos> = (0..l.height)
            .flat_map(|y| (0..l.width).map(move |x| GridPos::new(level, x, y)))
            .filter(|p| w.table_service(*p) == Some(trader))
            .flat_map(|p| Dir8::ALL.map(|d| p.offset(d.delta().0, d.delta().1)))
            .collect();
        for spot in spots.into_iter().chain(tables) {
            if w.is_passable(spot) && w.actor_at(spot).is_none() {
                w.player_mut().pos = spot;
                if w.person_in_reach(trader) {
                    w.refresh_sight();
                    return true;
                }
            }
        }
        false
    }

    /// Takes the first offer of a trader whose label holds `word`.
    fn take_offer(
        &mut self,
        w: &mut World,
        trader: Trader,
        pick: impl Fn(&str, Deal) -> bool,
    ) -> bool {
        if !self.stand_by(w, trader) {
            return false;
        }
        let Some(deal) = w
            .offers(trader)
            .into_iter()
            .find(|o| o.live && pick(&o.label.to_lowercase(), o.deal))
            .map(|o| o.deal)
        else {
            return false;
        };
        let before = (w.funds(), w.carried_items().len());
        let had = w.carried_items();
        self.act(w, Action::Deal(deal));
        let bought: Vec<ItemId> = w
            .carried_items()
            .into_iter()
            .filter(|i| !had.contains(i))
            .collect();
        self.own.extend(bought);
        // What would not fit lies at the looter's feet.
        let here = w.player().pos;
        let dropped: Vec<ItemId> = w
            .levels
            .get(here.level)
            .and_then(|l| l.cell(here.x, here.y))
            .map(|c| c.items.clone())
            .unwrap_or_default();
        self.own.extend(dropped);
        (w.funds(), w.carried_items().len()) != before
    }

    fn buy(&mut self, w: &mut World, trader: Trader, word: &str) -> bool {
        self.take_offer(w, trader, |label, deal| {
            matches!(deal, Deal::Buy(_)) && label.contains(word)
        })
    }

    fn count(&self, w: &World, kind: ItemKind) -> usize {
        w.carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == kind)
            .map(|i| w.item(i).count.max(1) as usize)
            .sum()
    }

    /// Kit, food and a bed: what is spent before the trail, in silver.
    fn make_ready(&mut self, w: &mut World) -> u32 {
        self.acts = 0;
        let before = w.funds();
        // A weapon, if the last one was lost.
        self.rearm(w);
        if !armed(w) {
            for word in ["iron spear", "iron handaxe", "iron dagger", "iron knife"] {
                if self.buy(w, Trader::Smith, word) {
                    break;
                }
            }
            self.rearm(w);
        }
        // Wounds close by themselves. A looter with bare hands stays poor.
        let hurt = w.player().health.wounds.iter().any(|_| true);
        if hurt {
            self.take_offer(w, Trader::Bonesetter, |_, d| d == Deal::Heal);
        }
        // The dead under the barrows are bone: something blunt for them.
        let blunt = |w: &World| {
            w.player().equipment[crate::entity::EquipSlot::MainHand.index()]
                .is_some_and(|i| matches!(w.item(i).kind, ItemKind::Mace | ItemKind::TwoHandedMace))
        };
        if !blunt(w) && w.funds() >= 1000 {
            let old = w.player().equipment[crate::entity::EquipSlot::MainHand.index()];
            if self.buy(w, Trader::Smith, "iron mace") {
                let mace = w
                    .carried_items()
                    .into_iter()
                    .chain(
                        w.levels[w.player().pos.level]
                            .cell(w.player().pos.x, w.player().pos.y)
                            .map(|c| c.items.clone())
                            .unwrap_or_default(),
                    )
                    .find(|i| w.item(*i).kind == ItemKind::Mace && Some(*i) != old);
                if let Some(mace) = mace {
                    self.free_main_hand(w);
                    self.act(
                        w,
                        Action::MoveItem(mace, ItemDest::Equip(crate::entity::EquipSlot::MainHand)),
                    );
                    // The old weapon goes to the fence.
                    if let Some(old) = old.filter(|_| blunt(w)) {
                        self.own.remove(&old);
                        if self.stand_by(w, Trader::Fence) {
                            self.act(w, Action::Deal(Deal::Sell(Trader::Fence, old)));
                        }
                    }
                }
            }
        }
        // A way into the sealed mounds first: a pickaxe, or a crowbar
        // and patience. Then a shovel for the buried ones.
        if self.count(w, ItemKind::Pickaxe) == 0
            && !self.buy(w, Trader::Smith, "pickaxe")
            && self.count(w, ItemKind::Crowbar) == 0
        {
            self.buy(w, Trader::Smith, "crowbar");
        }
        for (kind, word, want) in [
            // Two are enough, now that none burns through the digging. Each
            // one more is a piece of the grave goods left behind.
            (ItemKind::Torch, "torch", 2),
            (ItemKind::Rations, "ration", 2),
            (ItemKind::Bandage, "bandage", 3),
        ] {
            for _ in 0..want {
                if self.count(w, kind) >= want {
                    break;
                }
                if !self.buy(w, Trader::Outfitter, word) {
                    break;
                }
            }
        }
        // A shovel and a rope weigh more than the greedy will carry: the
        // buried and the fallen-in mounds are left for others.
        // Fill the waterskin.
        self.take_offer(w, Trader::Keeper, |_, d| {
            d == Deal::Order(crate::camp::Fare::Water)
        });
        // The night by the fire, and out at dawn.
        if crate::light::daylight_left(w.turn()) + 300 < crate::light::DAY_TURNS {
            self.take_offer(w, Trader::Keeper, |_, d| d == Deal::Lodge(Lodging::Fire));
        }
        before.saturating_sub(w.funds()) / 10
    }

    /// Sells everything carried that is not kit.
    fn sell(&mut self, w: &mut World) {
        self.acts = 0;
        if !w.at_camp() {
            return;
        }
        let worn: Vec<ItemId> = w.player().equipment.iter().flatten().copied().collect();
        let loot: Vec<ItemId> = w
            .carried_items()
            .into_iter()
            .filter(|i| {
                !worn.contains(i) && !self.own.contains(i) && w.item(*i).kind != ItemKind::Coins
            })
            .collect();
        // Everything goes to whoever pays most for it. The fence comes last
        // and takes what is left; a fresh quote at each table excludes sold
        // goods and the buyer's reserved mask.
        const BUYERS: [Trader; 5] = [
            Trader::Collector,
            Trader::Goldsmith,
            Trader::Witch,
            Trader::Smith,
            Trader::Fence,
        ];
        for trader in BUYERS {
            if !self.stand_by(w, trader) {
                continue;
            }
            for &item in &loot {
                let Some((price, _)) = w.bid(trader, item) else {
                    continue;
                };
                let better = BUYERS.iter().any(|other| {
                    *other != trader && w.bid(*other, item).is_some_and(|(bid, _)| bid > price)
                });
                if !better {
                    self.act(w, Action::Deal(Deal::Sell(trader, item)));
                }
            }
        }
        for item in loot {
            // Somebody turned out to be away from their table.
            if w.bid(Trader::Fence, item).is_some() && self.stand_by(w, Trader::Fence) {
                self.act(w, Action::Deal(Deal::Sell(Trader::Fence, item)));
            }
        }
        // Coin goes with the fence, not into the barrows.
        self.take_offer(w, Trader::Fence, |_, d| d == Deal::Deposit);
    }

    /// What is left over goes to whoever in camp teaches the looter what
    /// they want most. It is kept until it is enough for that.
    fn learn(&mut self, w: &mut World) -> u32 {
        let mut learned = 0;
        for rating in raises(self.background) {
            for teacher in crate::trainer::teachers(rating) {
                // Enough is kept back for a trip's kit and the way to a
                // new field.
                let spare = (w.funds() / 10).saturating_sub(KEEP_BACK) * 10;
                if w.tuition(rating).is_none_or(|price| price > spare)
                    || !self.stand_by_teacher(w, teacher)
                {
                    continue;
                }
                let before = w.rating(rating);
                self.act(w, Action::Learn(teacher, rating));
                learned += u32::from(w.rating(rating) > before);
            }
        }
        learned
    }

    fn stand_by_teacher(&mut self, w: &mut World, teacher: Teacher) -> bool {
        match teacher {
            Teacher::Stall(t) => self.stand_by(w, t),
            Teacher::People(Who::Fighter) => {
                let Some(p) = w.fighter_position() else {
                    return false;
                };
                let beside = Dir8::ALL
                    .map(|d| p.offset(d.delta().0, d.delta().1))
                    .into_iter()
                    .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none());
                if let Some(at) = beside {
                    w.player_mut().pos = at;
                    w.refresh_sight();
                }
                beside.is_some()
            }
            Teacher::People(who) => who.trader().is_some_and(|t| self.stand_by(w, t)),
        }
    }

    /// When the last three hauls of a field are under half the best
    /// three, the looter buys the way on and goes.
    fn move_on(&mut self, w: &mut World) {
        let Some(here) = w.region().map(|r| r.here) else {
            return;
        };
        let of_field: Vec<u32> = self
            .out
            .trips
            .iter()
            .filter(|t| t.slot == here)
            .map(|t| t.haul)
            .collect();
        // Nothing left that the looter can open: on at once.
        let bare = self
            .out
            .trips
            .last()
            .is_some_and(|t| t.slot == here && t.mounds == 0 && t.why == "the field is bare");
        if !bare {
            if of_field.len() < 4 {
                return;
            }
            let last: u32 = of_field.iter().rev().take(3).sum();
            let mut best = of_field.clone();
            best.sort_unstable_by(|a, b| b.cmp(a));
            let top: u32 = best.iter().take(3).sum();
            if last * 2 > top && of_field.len() < 12 {
                return;
            }
        }
        // The next field the looter does not know, from the old diggers.
        let known: Vec<usize> = w
            .region()
            .map(|r| (0..r.slots.len()).filter(|n| r.slots[*n].known).collect())
            .unwrap_or_default();
        let unvisited = known
            .iter()
            .copied()
            .find(|n| *n != here && !w.region().is_some_and(|r| r.slots[*n].visited));
        let to = match unvisited {
            Some(n) => n,
            None => {
                if !self.take_offer(w, Trader::Diggers, |_, d| d == Deal::FieldWord) {
                    return;
                }
                let Some(n) = w.region().and_then(|r| {
                    (0..r.slots.len()).find(|n| r.slots[*n].known && !known.contains(n))
                }) else {
                    return;
                };
                n
            }
        };
        match crate::region::move_field(w, to, &mut self.shelf, &mut |_| {}) {
            Ok(_) => {
                self.tried.clear();
                // Things are numbered anew in another field.
                self.own = w.carried_items().into_iter().collect();
                self.say(format!("moved to field {to}"));
                // Back to camp, to set out properly in the morning.
                let mut events = Vec::new();
                w.travel(&mut events);
            }
            Err(why) => self.say(format!("could not move to field {to}: {why}")),
        }
    }

    // ---- the field --------------------------------------------------------

    fn expedition(&mut self, w: &mut World) -> Trip {
        let region = w.region().expect("a region");
        let mut trip = Trip {
            slot: region.here,
            ring: region.slots[region.here].ring,
            ..Trip::default()
        };
        self.acts = 0;
        let wounds = &w.player().health.wounds;
        self.set_out_with = (
            wounds
                .iter()
                .filter(|x| x.severity == Severity::Serious)
                .count(),
            wounds.len(),
        );
        let before = w.funds();
        // Out of the camp by the signpost.
        if !self.by_post(w) {
            trip.why = "no signpost";
            return trip;
        }
        let here = trip.slot as u8;
        self.act(w, Action::TakeWay(here));
        if w.at_camp() {
            trip.why = "could not leave";
            return trip;
        }
        // Where the walk has eaten the day, make camp on the way and be
        // among the mounds at first light, as a looter on the map would.
        if w.over.is_none()
            && w.trail_turns() * 2 >= crate::light::DAY_TURNS
            && crate::light::daylight_left(w.turn()) < crate::light::DAY_TURNS / 2
        {
            w.sleep(1, &mut Vec::new());
        }
        trip.why = "the field is bare";
        let states: Vec<MoundState> = w.mounds().iter().map(|(_, s)| *s).collect();
        let kit: Vec<ItemKind> = w.carried_items().iter().map(|i| w.item(*i).kind).collect();
        self.say(format!(
            "out at {:?}, turn {}, {} mounds {:?}, carrying {:?}",
            w.player().pos,
            w.turn(),
            states.len(),
            states.iter().take(8).collect::<Vec<_>>(),
            kit
        ));
        loop {
            self.rearm(w);
            if let Some(why) = self.turn_back(w) {
                trip.why = why;
                break;
            }
            if self.spent() {
                trip.why = "lost";
                break;
            }
            let Some((m, mouth)) = self.next_mound(w) else {
                break;
            };
            self.tried.insert(mouth);
            let state = w.mounds()[m].1;
            if !self.walk_beside(w, mouth) {
                self.say(format!("  no way to mound {m} at {mouth:?}"));
                continue;
            }
            if !self.break_in(w, mouth) {
                self.say(format!(
                    "  could not break into {state:?} mound {m}, turn {} stamina {} acts {}",
                    w.turn(),
                    w.player().stamina,
                    self.acts
                ));
                continue;
            }
            trip.mounds += 1;
            let tier = w.mound_info(m).map_or(1, |i| i.tier);
            let size = w.mound_info(m).map_or(9, |i| i.size);
            let (from, held) = (w.turn(), self.worth_held(w));
            let hurt = w.player().health.wounds.len();
            let (burials, why) = self.delve(w);
            #[cfg(test)]
            {
                use crate::survey::note;
                note(format!("size {size}: turns below"), (w.turn() - from) as u32);
                note(format!("size {size}: burials"), burials);
                note(format!("size {size}: silver taken"), self.worth_held(w).saturating_sub(held));
                note(format!("size {size}: wounds"), w.player().health.wounds.len().saturating_sub(hurt) as u32);
                note(format!("size {size}: disturbance at the end"), w.cairns.zones.get(&(m as u16 + 1)).map_or(0, |u| u.level));
            }
            self.say(format!(
                "  {state:?} mound {m} tier {tier}: {burials} burials, turn {}, acts {}, funds {}, back on {:?}",
                w.turn(),
                self.acts,
                w.funds(),
                w.player().pos
            ));
            trip.burials += burials;
            if burials > 0 {
                trip.tier = trip.tier.max(tier);
            }
            if w.over.is_some() {
                trip.why = "died";
                return trip;
            }
            if let Some(why) = why {
                trip.why = why;
                break;
            }
        }
        if w.over.is_none() {
            self.go_home(w);
        }
        trip.home = w.at_camp() && w.over.is_none();
        trip.haul = w.funds().saturating_sub(before) / 10;
        trip
    }

    fn worth_held(&self, w: &World) -> u32 {
        w.carried_items().iter().filter(|i| !self.own.contains(i)).map(|i| {
            let it = w.item(*i);
            if it.kind == ItemKind::Coins { it.value() / 10 } else { it.value() / 20 }
        }).sum::<u32>()
    }

    /// Why the looter should go home now, if they should.
    fn turn_back(&self, w: &World) -> Option<&'static str> {
        let p = w.player();
        if p.health.dying.is_some() || p.health.is_down() {
            return Some("down");
        }
        // Wounds brought from camp, unpaid for, are carried; new ones
        // send the looter home.
        let serious = p
            .health
            .wounds
            .iter()
            .filter(|x| x.severity == Severity::Serious)
            .count();
        if serious > self.set_out_with.0 {
            return Some("hurt");
        }
        if p.health.wounds.len() >= self.set_out_with.1 + 3 {
            return Some("wounded");
        }
        // Greedy: slow and clumsy under the load is still walking.
        if w.burden() >= crate::carry::Burden::Overloaded {
            return Some("loaded");
        }
        if !armed(w) {
            return Some("unarmed");
        }
        if self.count(w, ItemKind::Torch) == 0 && w.carried_light().is_none() {
            return Some("no light");
        }
        // A barrow lord is a tier above the mound it keeps: without the
        // thing it cannot bear, the looter leaves it be.
        let here = p.pos;
        let lord = w.actors().any(|(id, a)| {
            a.alive
                && a.kind == crate::actor::ActorKind::BarrowLord
                && a.pos.level == here.level
                && a.pos.distance(here) <= 10
                && w.is_visible(a.pos)
                && w.bane_in_hand(id).is_none()
        });
        if lord {
            return Some("a lord");
        }
        if crate::light::daylight_left(w.turn()) < 900 {
            return Some("evening");
        }
        None
    }

    /// The nearest unopened mound first. If the last trip found none
    /// and the looter could not move on, look for what a crew overlooked.
    fn next_mound(&self, w: &World) -> Option<(usize, GridPos)> {
        let here = w.player().pos;
        let has = |k| self.count(w, k) > 0;
        let scavenge = self.out.trips.last().is_some_and(|t| {
            t.mounds == 0
                && t.why == "the field is bare"
                && w.region().is_some_and(|r| r.here == t.slot)
        });
        w.mounds()
            .iter()
            .enumerate()
            .filter(|(_, (at, _))| !self.tried.contains(at))
            .filter(|(_, (_, state))| match state {
                MoundState::Sealed => has(ItemKind::Pickaxe) || has(ItemKind::Crowbar),
                MoundState::Buried => has(ItemKind::Shovel),
                MoundState::Collapsed => has(ItemKind::Rope),
                MoundState::Open => true,
                MoundState::Plundered => scavenge,
            })
            .min_by_key(|(_, (at, state))| (*state == MoundState::Plundered, at.distance(here)))
            .map(|(m, (at, _))| (m, *at))
    }

    fn by_post(&mut self, w: &mut World) -> bool {
        if w.by_signpost() {
            return true;
        }
        let level = w.player().pos.level;
        let posts: Vec<GridPos> = w
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == level)
            .map(|(_, s)| s.pos)
            .collect();
        if w.at_camp() {
            for post in posts {
                for d in Dir8::ALL {
                    let p = post.offset(d.delta().0, d.delta().1);
                    if w.is_passable(p) && w.actor_at(p).is_none() {
                        w.player_mut().pos = p;
                        if w.by_signpost() {
                            w.refresh_sight();
                            return true;
                        }
                    }
                }
            }
            return false;
        }
        posts.into_iter().any(|post| self.walk_beside(w, post))
    }

    /// Back up to the surface, to the signpost, and down the trail. A
    /// walk to the post can end down a sinkhole, so it is tried again
    /// from wherever the looter ends up.
    fn go_home(&mut self, w: &mut World) {
        let here = w.region().map_or(0, |r| r.here) as u8;
        for _ in 0..4 {
            for _ in 0..6 {
                if w.player().pos.level == 0 || w.over.is_some() {
                    break;
                }
                self.climb_out(w);
            }
            if w.player().pos.level != 0 {
                let at = w.player().pos;
                self.say(format!(
                    "could not climb out at {at:?}, in pit {}",
                    w.in_pit()
                ));
                self.sketch(w);
                return;
            }
            for _ in 0..3 {
                if self.by_post(w) {
                    break;
                }
            }
            for _ in 0..20 {
                if w.at_camp() || w.over.is_some() || w.player().pos.level != 0 {
                    break;
                }
                if self.fight(w) {
                    continue;
                }
                // A refused trip costs no time. Let a distant pursuer
                // catch up or lose the trail before trying to leave.
                if w.fight_on {
                    self.act(w, Action::Wait);
                } else {
                    self.act(w, Action::TakeWay(here));
                }
            }
            if w.at_camp() || w.over.is_some() {
                return;
            }
        }
        self.say(format!("stuck on the field at {:?}", w.player().pos));
    }

    /// Under CAMPAIGN_TRACE, the ground about the looter: `@` the
    /// looter, `<` a stair up, `x` given up on, `a` someone, a capital
    /// for a thing in the way and a small letter for one that is not.
    fn sketch(&mut self, w: &World) {
        if std::env::var_os("CAMPAIGN_TRACE").is_none() {
            return;
        }
        let here = w.player().pos;
        let l = &w.levels[here.level];
        for y in here.y - 8..=here.y + 8 {
            let row: String = (here.x - 16..=here.x + 16)
                .map(|x| {
                    let p = GridPos::new(here.level, x, y);
                    if p == here {
                        return '@';
                    }
                    if w.actor_at(p).is_some() {
                        return 'a';
                    }
                    if self.tried.contains(&p) {
                        return 'x';
                    }
                    if l.tile(x, y).is_walkable() && !self.walkable(w, p) {
                        return '!';
                    }
                    let first = l.cell(x, y).and_then(|c| c.structures.first().copied());
                    if let Some(s) = first {
                        let c = format!("{:?}", w.structure(s).kind)
                            .chars()
                            .next()
                            .unwrap_or('?');
                        return if w.is_passable(p) {
                            c.to_ascii_lowercase()
                        } else {
                            c
                        };
                    }
                    match l.tile(x, y) {
                        crate::tile::Tile::StairsUp => '<',
                        t if t.is_walkable() => '.',
                        _ => '#',
                    }
                })
                .collect();
            eprintln!("      {row}");
        }
    }

    // ---- walking ----------------------------------------------------------

    /// Whether a cell can be walked, or worked open on the way.
    fn walkable(&self, w: &World, p: GridPos) -> bool {
        let Some(cell) = w.levels.get(p.level).and_then(|l| l.cell(p.x, p.y)) else {
            return false;
        };
        if self.tried.contains(&p) {
            return false;
        }
        if w.is_passable(p) {
            return true;
        }
        cell.tile.is_walkable()
            && cell.structures.iter().all(|s| {
                let st = w.structure(*s);
                !st.blocks_movement()
                    || matches!(st.kind, StructureKind::Door | StructureKind::Portcullis)
            })
    }

    /// A walk on this level to a cell `goal` accepts: round whoever stands
    /// about where there is a way, and otherwise through where they stand.
    fn route(&self, w: &World, goal: impl Fn(GridPos) -> bool) -> Option<Vec<GridPos>> {
        self.route_past(w, &goal, |p| w.actor_at(p).is_none())
            .or_else(|| self.route_past(w, &goal, |_| true))
    }

    fn route_past(
        &self,
        w: &World,
        goal: impl Fn(GridPos) -> bool,
        free: impl Fn(GridPos) -> bool,
    ) -> Option<Vec<GridPos>> {
        let start = w.player().pos;
        let l = &w.levels[start.level];
        let index = |p: GridPos| (p.y * l.width + p.x) as usize;
        let mut from: Vec<Option<GridPos>> = vec![None; (l.width * l.height) as usize];
        let mut queue = VecDeque::from([start]);
        from[index(start)] = Some(start);
        while let Some(p) = queue.pop_front() {
            if p != start && goal(p) || (p == start && goal(p)) {
                let mut way = vec![p];
                let mut at = p;
                while at != start {
                    at = from[index(at)]?;
                    way.push(at);
                }
                way.reverse();
                way.remove(0);
                return Some(way);
            }
            for d in Dir8::ALL {
                let n = p.offset(d.delta().0, d.delta().1);
                if n.x < 0 || n.y < 0 || n.x >= l.width || n.y >= l.height {
                    continue;
                }
                if from[index(n)].is_none() && free(n) && (goal(n) || self.walkable(w, n)) {
                    from[index(n)] = Some(p);
                    queue.push_back(n);
                }
            }
        }
        None
    }

    /// Strikes back at whatever is at the looter's side.
    fn fight(&mut self, w: &mut World) -> bool {
        if w.player().health.is_down() || w.player().health.dying.is_some() {
            self.recover(w);
            return false;
        }
        let here = w.player().pos;
        let foe = w
            .actors()
            .filter(|(id, a)| {
                id.0 != 0
                    && a.alive
                    && a.pos.level == here.level
                    && a.pos.is_adjacent(here)
                    && a.kind.stats().is_some()
                    && w.hand_of(*id).is_none()
            })
            .map(|(id, a)| (id, a.pos))
            .next();
        let Some((foe, at)) = foe else {
            return false;
        };
        if !w.fight_on && w.actor(foe).mind.state != crate::ai::State::Hunting {
            return false;
        }
        let Some(d) = Dir8::ALL
            .into_iter()
            .find(|d| here.offset(d.delta().0, d.delta().1) == at)
        else {
            return false;
        };
        let before = w.player().next_time;
        self.act(w, Action::Move(d));
        // A blow that could not be struck spends no time.
        w.player().next_time != before
    }

    /// Nobody digs with something coming for them: the looter turns round,
    /// lets it come, and fights it. False if it is time to go instead.
    fn face_what_comes(&mut self, w: &mut World) -> bool {
        for _ in 0..40 {
            if !w.hunted() {
                return true;
            }
            if w.over.is_some() || self.spent() || self.turn_back(w).is_some() {
                return false;
            }
            if !self.fight(w) {
                self.act(w, Action::Wait);
            }
        }
        // It keeps its distance, or cannot get here.
        !w.hunted()
    }

    /// Takes up the weapon again, after a fright or a fall made the
    /// looter drop it.
    fn rearm(&mut self, w: &mut World) {
        use crate::entity::EquipSlot;
        if armed(w) {
            return;
        }
        let here = w.player().pos;
        let weapon = |w: &World, i: &ItemId| is_weapon(w.item(*i).kind);
        let dropped = self.own.iter().copied().find(|i| {
            weapon(w, i)
                && matches!(w.item(*i).location, ItemLocation::Ground(p) if p.level == here.level && p.distance(here) <= 8)
                && w.at_camp() == (here.level == w.camp.level.unwrap_or(usize::MAX))
        });
        if let Some(item) = dropped {
            if let ItemLocation::Ground(at) = w.item(item).location {
                if at != here && !w.at_camp() {
                    self.walk_beside(w, at);
                }
                // Straight into the hand, if the pack is full.
                self.free_main_hand(w);
                self.act(
                    w,
                    Action::MoveItem(item, ItemDest::Equip(EquipSlot::MainHand)),
                );
                if armed(w) {
                    return;
                }
                self.act(
                    w,
                    Action::Interact(InteractionTarget::Item(item), Interaction::Take),
                );
            }
        }
        let carried = w
            .carried_items()
            .into_iter()
            .find(|i| weapon(w, i) && self.own.contains(i));
        if let Some(item) = carried {
            self.free_main_hand(w);
            self.act(
                w,
                Action::MoveItem(item, ItemDest::Equip(EquipSlot::MainHand)),
            );
        }
    }

    /// Whatever is in the main hand goes to the other, or the pack.
    fn free_main_hand(&mut self, w: &mut World) {
        use crate::entity::EquipSlot;
        if let Some(held) = w.player().equipment[EquipSlot::MainHand.index()] {
            if w.player().equipment[EquipSlot::OffHand.index()].is_none() {
                self.act(
                    w,
                    Action::MoveItem(held, ItemDest::Equip(EquipSlot::OffHand)),
                );
            } else if let Some(pack) = w.carried_storages().first().copied() {
                self.act(w, Action::MoveItem(held, ItemDest::Container(pack, None)));
            }
        }
    }

    /// Binds what is bleeding, while bandages last and nothing is near.
    fn bandage(&mut self, w: &mut World) {
        for _ in 0..4 {
            if w.fight_on || self.spent() || !w.player().health.wounds.iter().any(|x| !x.treated) {
                return;
            }
            let before = w.player().next_time;
            self.act(w, Action::Treat);
            self.finish_task(w);
            if w.player().next_time == before {
                return;
            }
        }
    }

    /// Climbs out of a pit, whichever side will have it.
    fn out_of_pit(&mut self, w: &mut World) {
        for _ in 0..30 {
            if !w.in_pit() || w.over.is_some() || self.spent() {
                return;
            }
            // What stands at the edge is fought from below first.
            if self.fight(w) {
                continue;
            }
            for d in Dir8::ALL {
                self.act(w, Action::Move(d));
                if !w.in_pit() {
                    return;
                }
            }
            self.catch_breath(w);
        }
    }

    /// Sits until the breath is back, when nothing is about.
    fn catch_breath(&mut self, w: &mut World) {
        for _ in 0..6 {
            let p = w.player();
            if p.stamina * 4 >= p.stamina_max() * 3 || self.spent() || foe_beside(w) {
                return;
            }
            let before = p.stamina;
            if !w.fight_on {
                self.act(w, Action::Rest);
                self.finish_task(w);
            }
            // No rest with something hunting about: stand still and
            // breathe, which is slower.
            for _ in 0..30 {
                if w.player().stamina > before || foe_beside(w) || self.spent() {
                    break;
                }
                self.act(w, Action::Wait);
            }
            if w.player().stamina <= before {
                return;
            }
        }
    }

    /// Down or bleeding out: bandages while they last, then waiting on
    /// whatever comes.
    fn recover(&mut self, w: &mut World) {
        for _ in 0..300 {
            let h = &w.player().health;
            if w.over.is_some() || self.spent() || !(h.is_down() || h.dying.is_some()) {
                return;
            }
            let before = w.player().next_time;
            self.act(w, Action::Treat);
            if w.player().next_time == before {
                self.act(w, Action::Wait);
            }
        }
    }

    /// Walks to a cell beside `target`. False if no way was found.
    fn walk_beside(&mut self, w: &mut World, target: GridPos) -> bool {
        self.walk(w, |p| {
            p.level == target.level && p.is_adjacent(target) && p != target
        })
    }

    fn walk(&mut self, w: &mut World, goal: impl Fn(GridPos) -> bool + Copy) -> bool {
        self.walk_until(w, goal, |_, _| false)
    }

    fn walk_until(
        &mut self,
        w: &mut World,
        goal: impl Fn(GridPos) -> bool + Copy,
        stop: impl Fn(&Self, &World) -> bool,
    ) -> bool {
        for _ in 0..12 {
            self.out_of_pit(w);
            if goal(w.player().pos) {
                return true;
            }
            let Some(way) = self.route(w, goal) else {
                return false;
            };
            let mut blocked = false;
            for next in way {
                if w.over.is_some() || stop(self, w) {
                    return false;
                }
                while !self.spent() && self.fight(w) {
                    if w.over.is_some() || w.player().health.is_down() {
                        return false;
                    }
                }
                if w.player().stamina <= 0 && !w.fight_on {
                    self.act(w, Action::Rest);
                    self.finish_task(w);
                }
                let here = w.player().pos;
                let Some(d) = Dir8::ALL
                    .into_iter()
                    .find(|d| here.offset(d.delta().0, d.delta().1) == next)
                else {
                    blocked = true;
                    break;
                };
                if !w.is_passable(next) {
                    self.open_way(w, next);
                }
                // What is about to strike the next tile is let go by first.
                for _ in 0..4 {
                    let struck = w.struck_next();
                    if w.over.is_some() || !struck.contains(&next) || struck.contains(&here) {
                        break;
                    }
                    self.act(w, Action::Wait);
                }
                self.act(w, Action::Move(d));
                // A trap found in the way: take it apart, or step on it
                // softly and trust to luck.
                if w.player().pos == here {
                    let disarm = w.interactions_at(next).into_iter().find(|(t, i)| {
                        matches!(t, InteractionTarget::Trap(_)) && *i == Interaction::Disarm
                    });
                    if let Some((target, how)) = disarm {
                        self.act(w, Action::Interact(target, how));
                        self.finish_task(w);
                        self.act(w, Action::Move(d));
                    }
                    if w.player().pos == here && w.over.is_none() {
                        self.act(w, Action::Sneak(d));
                    }
                }
                if w.player().pos != next {
                    if w.player().pos.level != here.level {
                        return goal(w.player().pos);
                    }
                    if w.actor_at(next).is_some() {
                        // One fresh from death's door cannot strike back,
                        // so whatever holds the way is drawn off it.
                        for _ in 0..4 {
                            if !w.player().health.stabilised || !self.dodge(w) {
                                break;
                            }
                        }
                        // Somebody with no quarrel stands in the way: give
                        // them time to move on.
                        for _ in 0..10 {
                            if w.over.is_some()
                                || w.hunter_in_view().is_some()
                                || w.actor_at(next).is_none()
                            {
                                break;
                            }
                            self.act(w, Action::Wait);
                        }
                    } else if !w.is_passable(next) {
                        self.tried.insert(next);
                    }
                    blocked = true;
                    break;
                }
            }
            if !blocked {
                return goal(w.player().pos);
            }
        }
        goal(w.player().pos)
    }

    /// A step away from whatever is hunting at the looter's side. With no
    /// room to step, it waits. False if nothing is hunting there.
    fn dodge(&mut self, w: &mut World) -> bool {
        let here = w.player().pos;
        let Some(foe) = w
            .actors()
            .find(|(id, a)| {
                id.0 != 0
                    && a.alive
                    && a.pos.is_adjacent(here)
                    && a.mind.state == crate::ai::State::Hunting
                    && w.hand_of(*id).is_none()
            })
            .map(|(_, a)| a.pos)
        else {
            return false;
        };
        if self.spent() || w.over.is_some() {
            return false;
        }
        let away = Dir8::ALL
            .into_iter()
            .filter(|d| {
                let p = here.offset(d.delta().0, d.delta().1);
                w.is_passable(p) && w.actor_at(p).is_none()
            })
            .max_by_key(|d| here.offset(d.delta().0, d.delta().1).distance(foe));
        self.act(w, away.map_or(Action::Wait, Action::Move));
        true
    }

    /// Opens a door in the way, by hand, by force or by breaking it.
    fn open_way(&mut self, w: &mut World, at: GridPos) {
        for (target, how) in w.interactions_at(at) {
            if matches!(
                how,
                Interaction::Open
                    | Interaction::Force
                    | Interaction::Unlock
                    | Interaction::Break
                    | Interaction::Work(Job::LiftGate)
            ) {
                for _ in 0..6 {
                    self.catch_breath(w);
                    // A hunter in view prevents lifting a gate. Repeating
                    // that refusal costs no time, so the ghost never fades
                    // and a pursuer never gets close enough to fight.
                    if how == Interaction::Work(Job::LiftGate) {
                        for _ in 0..12 {
                            if w.over.is_some() || self.spent() {
                                return;
                            }
                            if w.hunter_in_view().is_none() {
                                break;
                            }
                            if !self.fight(w) {
                                self.act(w, Action::Wait);
                            }
                        }
                    }
                    self.act(w, Action::Interact(target, how));
                    self.finish_task(w);
                    if w.is_passable(at) {
                        return;
                    }
                }
            }
        }
    }

    fn finish_task(&mut self, w: &mut World) {
        for _ in 0..2000 {
            if w.task().is_none() || w.over.is_some() || self.spent() {
                return;
            }
            if w.fight_on {
                self.act(w, Action::Stop);
                return;
            }
            self.act(w, Action::Continue);
        }
    }

    // ---- under the mound -------------------------------------------------

    /// Through the mouth of a mound and down. False if the way would not
    /// open.
    fn break_in(&mut self, w: &mut World, mouth: GridPos) -> bool {
        for _ in 0..12 {
            if w.over.is_some() {
                return false;
            }
            if w.player().pos.level != 0 {
                return true;
            }
            if !self.face_what_comes(w) {
                return false;
            }
            let offered = w.interactions_at(mouth);
            let pick = offered
                .iter()
                .find(|(_, i)| {
                    matches!(
                        i,
                        Interaction::Work(Job::BreakCapstone)
                            | Interaction::Work(Job::DigOut)
                            | Interaction::Work(Job::ClearRubble)
                    )
                })
                .or_else(|| {
                    offered
                        .iter()
                        .find(|(_, i)| matches!(i, Interaction::Work(Job::PryCapstone)))
                })
                .or_else(|| offered.iter().find(|(_, i)| *i == Interaction::TieRope))
                .or_else(|| offered.iter().find(|(_, i)| *i == Interaction::Climb))
                .copied();
            if let Some((target, how)) = pick {
                if w.player().stamina <= 1 {
                    self.act(w, Action::Rest);
                    self.finish_task(w);
                }
                self.act(w, Action::Interact(target, how));
                self.finish_task(w);
                if crate::light::daylight_left(w.turn()) < 600 {
                    return false;
                }
                continue;
            }
            // Open: get the breath back, and step onto the mouth.
            self.catch_breath(w);
            self.light(w);
            let here = w.player().pos;
            if let Some(d) = Dir8::ALL
                .into_iter()
                .find(|d| here.offset(d.delta().0, d.delta().1) == mouth)
            {
                self.act(w, Action::Move(d));
            }
            if w.player().pos.level == 0 {
                return false;
            }
        }
        w.player().pos.level != 0
    }

    /// Lights a torch, if none is burning.
    fn light(&mut self, w: &mut World) {
        if w.carried_light().is_some() {
            return;
        }
        let torch = w
            .carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == ItemKind::Torch && !w.item(*i).lit)
            .min_by_key(|i| !matches!(w.item(*i).location, ItemLocation::Equipped(_)));
        // A hand for it: the shield goes on the back.
        let hands = [
            crate::entity::EquipSlot::OffHand,
            crate::entity::EquipSlot::MainHand,
        ];
        // One put out for the digging is still in the hand.
        let held = torch.is_some_and(|t| {
            hands
                .iter()
                .any(|s| w.player().equipment[s.index()] == Some(t))
        });
        if torch.is_some()
            && !held
            && hands
                .iter()
                .all(|s| w.player().equipment[s.index()].is_some())
        {
            if let Some(off) = w.player().equipment[crate::entity::EquipSlot::OffHand.index()] {
                for pack in w.carried_storages() {
                    self.act(w, Action::MoveItem(off, ItemDest::Container(pack, None)));
                    if w.player().equipment[crate::entity::EquipSlot::OffHand.index()].is_none() {
                        break;
                    }
                }
            }
        }
        if let Some(torch) = torch {
            self.act(
                w,
                Action::Interact(InteractionTarget::Item(torch), Interaction::Light),
            );
        }
    }

    /// The things worth going to on this level, nearest first.
    fn worth_a_look(&self, w: &World, seen: &HashSet<StructureId>) -> Vec<GridPos> {
        let level = w.player().pos.level;
        let mut out: Vec<GridPos> = w
            .structures()
            .filter(|(id, s)| {
                s.pos.level == level
                    && !s.gone
                    && !s.hidden
                    && !seen.contains(id)
                    && s.container.is_some()
                    && matches!(
                        s.kind,
                        StructureKind::Sarcophagus
                            | StructureKind::PitGrave
                            | StructureKind::Coffin
                            | StructureKind::Urn
                            | StructureKind::Chest
                            | StructureKind::Niche
                            | StructureKind::Flagstone
                            | StructureKind::Altar
                            | StructureKind::OfferingTable
                            | StructureKind::Plinth
                            | StructureKind::Remains
                    )
            })
            .map(|(_, s)| s.pos)
            .collect();
        let here = w.player().pos;
        out.sort_by_key(|p| p.distance(here));
        out.truncate(12);
        out
    }

    /// Goes through the burials in reach of where the looter came down.
    /// The burials gone through, and why the looter stopped if it was
    /// time to go home.
    fn delve(&mut self, w: &mut World) -> (u32, Option<&'static str>) {
        let way_in = w.player().pos;
        self.light(w);
        let mut seen: HashSet<StructureId> = HashSet::new();
        let mut burials = 0;
        for _ in 0..40 {
            while !self.spent() && self.fight(w) {}
            self.bandage(w);
            if let Some(why) = self.turn_back(w) {
                self.climb_back(w, way_in);
                return (burials, Some(why));
            }
            self.rearm(w);
            self.light(w);
            self.catch_breath(w);
            let near = self.worth_a_look(w, &seen);
            // Only what lies within reach of this mound's stair.
            let Some(target) = near.into_iter().find(|p| p.distance(way_in) <= 30) else {
                break;
            };
            let ids: Vec<StructureId> = w
                .structures()
                .filter(|(_, s)| s.pos == target)
                .map(|(id, _)| id)
                .collect();
            seen.extend(ids.iter().copied().filter(|id| !w.structure(*id).hidden));
            // A long walk to a coffin can reveal a lord or end in a
            // serious wound. Stop going deeper as soon as that happens.
            if !self.walk_until(
                w,
                |p| p != target && p.is_adjacent(target),
                |bot, w| bot.turn_back(w).is_some(),
            ) || self.turn_back(w).is_some()
            {
                continue;
            }
            if self.loot(w, &ids) {
                burials += 1;
            }
        }
        self.climb_back(w, way_in);
        (burials, None)
    }

    /// Back to where the looter came down, and up.
    fn climb_back(&mut self, w: &mut World, way_in: GridPos) {
        if w.player().pos.level == 0 {
            return;
        }
        self.walk(w, |p| p == way_in);
        self.climb_out(w);
    }

    /// A torch can close a dark vault behind the looter. Repeat the
    /// answer from inside and cross the threshold before relighting it.
    fn leave_dark_vault(&mut self, w: &mut World) {
        let here = w.player().pos;
        let Some(vault) = w.puzzles().iter().find(|p| {
            let (x, y, width, height) = p.room;
            p.template == crate::puzzle::Template::Dark
                && p.solved
                && p.level as usize == here.level
                && (x..x + width).contains(&here.x)
                && (y..y + height).contains(&here.y)
                && w.structure(p.seal).blocks_movement()
        }) else {
            return;
        };
        let door = w.structure(vault.seal).pos;
        let outside = vault.outside;
        let light = w.carried_light().map(InteractionTarget::Item);
        if let Some(item) = light {
            self.act(w, Action::Interact(item, Interaction::Snuff));
        }
        for _ in 0..crate::puzzle::rules().dark_turns {
            if w.is_passable(door) || w.over.is_some() || self.spent() || foe_beside(w) {
                break;
            }
            self.act(w, Action::Wait);
        }
        if !w.is_passable(door) || !self.walk(w, |p| p == outside) {
            return;
        }
        if let Some(item) = light {
            self.act(w, Action::Interact(item, Interaction::Light));
        }
    }

    /// Up from where the looter stands: the stair, the rope, or a step.
    fn climb_out(&mut self, w: &mut World) {
        let level = w.player().pos.level;
        if level == 0 {
            return;
        }
        // Turning a back on something gives it a free blow: finish it.
        while !self.spent() && self.fight(w) {}
        self.recover(w);
        self.out_of_pit(w);
        self.leave_dark_vault(w);
        self.act(w, Action::TakeStair);
        if w.player().pos.level != level {
            return;
        }
        let here = w.player().pos;
        let offered: Vec<(InteractionTarget, Interaction)> = Dir8::ALL
            .into_iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .chain([here])
            .flat_map(|p| w.interactions_at(p))
            .collect();
        for (target, how) in offered {
            if how == Interaction::Climb {
                self.act(w, Action::Interact(target, how));
                if w.player().pos.level != level {
                    return;
                }
            }
        }
        // The nearest stair up on this level, however far.
        let tile_up =
            |w: &World, p: GridPos| w.levels[p.level].tile(p.x, p.y) == crate::tile::Tile::StairsUp;
        for _ in 0..3 {
            let mut way = self.route(w, |p| tile_up(w, p));
            if way.is_none() {
                // A door given up on may be the only way out: try it again.
                self.tried.retain(|p| p.level != level);
                way = self.route(w, |p| tile_up(w, p));
            }
            let Some(way) = way else {
                break;
            };
            let Some(up) = way.last().copied() else {
                break;
            };
            self.walk(w, |p| p == up);
            if w.player().pos.level != level {
                return;
            }
            self.act(w, Action::TakeStair);
            if w.player().pos.level != level {
                return;
            }
        }
    }

    /// Search once by an opened stone coffin for a second layer and any
    /// nearby wall finds. An empty decoy gives the direction to search.
    fn search_grave(&mut self, w: &mut World, id: StructureId) {
        let st = w.structure(id);
        if !matches!(
            st.kind,
            StructureKind::Sarcophagus | StructureKind::PitGrave
        ) || st.state != OpenState::Open
            || !st.pos.is_adjacent(w.player().pos)
            || self.spent()
            || w.over.is_some()
            || foe_beside(w)
        {
            return;
        }
        let at = st.pos;
        if let Some(dir) = w.decoy_direction(id) {
            let (dx, dy) = dir.delta();
            let next = at.offset(dx, dy);
            if w.is_passable(next) && !self.walk(w, |p| p == next) {
                return;
            }
        }
        if !self.spent() && w.over.is_none() && !foe_beside(w) {
            self.act(w, Action::Search);
        }
    }

    /// Opens a burial and takes the dearest of what is in it. Whether
    /// anything was in it.
    fn loot(&mut self, w: &mut World, ids: &[StructureId]) -> bool {
        let mut found = false;
        for id in ids {
            let at = w.structure(*id).pos;
            // Read the same chisel marks as a player. Check the lid before
            // touching it in a crypt with a warning, and try to cut the cord
            // only when the trap actually shows up in the Use list.
            if w.structure(*id).kind == StructureKind::Sarcophagus
                && w.structure(*id).state == OpenState::Closed
                && w.burial_profile_at(at)
                    .is_some_and(|p| p.hazards != crate::burials::Hazards::Clear)
                && !foe_beside(w)
            {
                self.act(w, Action::Search);
                if let Some((target, how)) = w
                    .interactions_at(at)
                    .into_iter()
                    .find(|(_, how)| *how == Interaction::Disarm)
                {
                    self.act(w, Action::Interact(target, how));
                }
                if w.over.is_some() || self.spent() || foe_beside(w) {
                    return found;
                }
            }
            for _ in 0..4 {
                if w.structure(*id).state == OpenState::Open {
                    break;
                }
                let offered = w.interactions_at(at);
                let pick = [
                    Interaction::Work(Job::PryLid),
                    Interaction::Work(Job::DigGrave),
                    Interaction::Open,
                    Interaction::Unlock,
                    Interaction::Rummage,
                    Interaction::Break,
                    Interaction::Smash,
                ]
                .into_iter()
                .find_map(|how| {
                    offered
                        .iter()
                        .find(|(t, i)| *i == how && *t == InteractionTarget::Structure(*id))
                        .copied()
                });
                let Some((target, how)) = pick else {
                    break;
                };
                if w.player().stamina <= 1 && !w.fight_on {
                    self.act(w, Action::Rest);
                    self.finish_task(w);
                }
                self.act(w, Action::Interact(target, how));
                self.finish_task(w);
                while !self.spent() && self.fight(w) {
                    if w.over.is_some() {
                        return found;
                    }
                }
            }
            self.search_grave(w, *id);
            if w.over.is_some() {
                return found;
            }
            if let Some(storage) = w.structure(*id).container {
                if !w.storage_in_reach(storage) {
                    continue;
                }
                let mut inside: Vec<ItemId> = w
                    .container(storage)
                    .items()
                    .into_iter()
                    .map(|(i, _, _)| i)
                    .collect();
                if !inside.is_empty() {
                    found = true;
                }
                // The dearest for its weight first.
                inside.sort_by_key(|i| {
                    let it = w.item(*i);
                    std::cmp::Reverse(it.value() * 10 / it.weight().max(1))
                });
                for item in inside {
                    if !worth_carrying(w, item) {
                        continue;
                    }
                    for pack in w.carried_storages() {
                        self.act(w, Action::MoveItem(item, ItemDest::Container(pack, None)));
                        if !matches!(w.item(item).location, ItemLocation::Container(c) if c == storage)
                        {
                            break;
                        }
                    }
                }
            }
        }
        // What lies on the floor round about.
        let here = w.player().pos;
        for d in Dir8::ALL.into_iter().map(Some).chain([None]) {
            let p = d.map_or(here, |d| here.offset(d.delta().0, d.delta().1));
            let lying: Vec<ItemId> = w
                .levels
                .get(p.level)
                .and_then(|l| l.cell(p.x, p.y))
                .map(|c| c.items.clone())
                .unwrap_or_default();
            for item in lying {
                if worth_carrying(w, item) {
                    found = true;
                    self.act(
                        w,
                        Action::Interact(InteractionTarget::Item(item), Interaction::Take),
                    );
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_looter_faces_a_pursuer_before_taking_the_trail_home() {
        let b = Background::Knight;
        let mut w = World::new_practice(7, "Greedy", b.character(), Some(b));
        let trail = w.camp.trailhead.unwrap();
        w.player_mut().pos = trail;
        let hunter = w
            .spawn_actor(crate::ActorKind::Bogwalker, trail.offset(0, 3))
            .unwrap();
        w.refresh_sight();
        w.start_hunting(hunter, false, &mut Vec::new());
        w.fight_on = true;
        let before = w.turn();
        w.perform(Action::TakeWay(0));
        assert_eq!(w.turn(), before);
        assert!(!w.at_camp());
        Bot::new(&w, b).go_home(&mut w);
        assert!(!w.actor(hunter).alive);
        assert!(w.at_camp());
    }

    #[test]
    fn a_looter_who_cannot_strike_draws_the_foe_out_of_the_doorway() {
        let b = Background::Warrior;
        let mut w = World::from_rows(
            &[
                "###########",
                "#....#....#",
                "#...@.....#",
                "#....#....#",
                "###########",
            ],
            b,
            7,
        );
        w.player_mut().health.stabilised = true;
        let door = w.player().pos.offset(1, 0);
        let hunter = w.spawn_actor(crate::ActorKind::BoneWalker, door).unwrap();
        w.refresh_sight();
        w.start_hunting(hunter, false, &mut Vec::new());
        let before = w.turn();
        let beyond = door.offset(3, 0);
        let there = Bot::new(&w, b).walk(&mut w, |p| p == beyond);
        assert!(w.turn() > before, "the looter stood still");
        assert!(there || w.over.is_some() || w.player().health.is_down());
    }

    #[test]
    fn the_looter_waits_out_a_haunting_before_lifting_the_gate() {
        let b = Background::Warrior;
        let mut w = World::from_rows(&["#######", "#..@..#", "#######"], b, 7);
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Ground(w.player().pos))
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        let gate = w.player().pos.offset(1, 0);
        w.spawn_structure(StructureKind::Portcullis, gate);
        let ghost = w
            .spawn_actor(crate::ActorKind::Poltergeist, w.player().pos.offset(-2, 0))
            .unwrap();
        w.start_hunting(ghost, false, &mut Vec::new());
        w.refresh_sight();
        assert_eq!(w.hunter_in_view(), Some(ghost));
        Bot::new(&w, b).open_way(&mut w, gate);
        assert!(!w.actor(ghost).alive);
        assert!(w.is_passable(gate));
    }

    #[test]
    fn the_looter_takes_offerings_and_rings_to_their_buyers_and_keeps_the_mask() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Greedy", b.character(), Some(b));
        w.start_at_camp(b.silver());
        w.region = Some(crate::region::Region::new(7));
        let mut bot = Bot::new(&w, b);
        let [mask, jar, figure, ring] = [
            ItemKind::BurialMask,
            ItemKind::OrganJar,
            ItemKind::Figurine,
            ItemKind::Ring,
        ]
        .map(|kind| {
            w.hand(crate::loot::Find::plain(kind), &mut Vec::new())
                .unwrap()
        });
        let expected = w.bid(Trader::Collector, figure).unwrap().0
            + w.bid(Trader::Goldsmith, ring).unwrap().0
            + w.bid(Trader::Witch, jar).unwrap().0;
        let before = w.funds();
        let fee = (w.purse() + expected) * crate::data::data().camp.fence.bank_fee / 100;
        assert!(w.promised(mask));
        bot.sell(&mut w);
        assert_eq!(w.funds(), before + expected - fee);
        assert!(w.carried_items().contains(&mask));
        for sold in [figure, ring, jar] {
            assert!(!w.carried_items().contains(&sold));
        }
    }

    #[test]
    fn the_looter_must_find_a_loose_stone_before_counting_its_coins() {
        let mut w = World::from_rows(&["#####", "#@S.#", "#####"], Background::Thief, 7);
        let mut bot = Bot::new(&w, Background::Thief);
        let grave = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sarcophagus)
            .unwrap()
            .0;
        w.structures[grave.0 as usize].state = OpenState::Open;
        let wall = w.player().pos.offset(0, -1);
        let id = w.spawn_structure(StructureKind::Flagstone, wall);
        w.structures[id.0 as usize].hidden = true;
        w.stock(id, crate::loot::coins(5));
        let coins = w.container(w.structure(id).container.unwrap()).items()[0].0;
        let seen = HashSet::from([grave]);
        assert!(!bot.worth_a_look(&w, &seen).contains(&wall));
        w.play_rng = (0..1000)
            .map(crate::rng::Rng::new)
            .find(|rng| {
                let mut rng = rng.clone();
                (rng.range(1, 6), rng.range(1, 6)) == (6, 6)
            })
            .unwrap();
        let before = w.turn();
        bot.search_grave(&mut w, grave);
        assert!(w.turn() > before);
        assert!(bot.worth_a_look(&w, &seen).contains(&wall));
        assert!(bot.loot(&mut w, &[id]));
        assert!(w.carried_items().contains(&coins));
    }

    #[test]
    fn the_looter_snuffs_the_torch_to_leave_a_dark_vault() {
        let mut w = crate::puzzle::tests::halls_at(crate::puzzle::Template::Dark, 2);
        w.actors.truncate(1);
        let outside = w.puzzles()[0].outside;
        let door = w.structure(w.puzzles()[0].seal).pos;
        w.player_mut().pos = door.offset(1, 0);
        w.refresh_sight();
        let mut bot = Bot::new(&w, Background::Gravedigger);
        for _ in 0..crate::puzzle::rules().dark_turns {
            bot.act(&mut w, Action::Wait);
        }
        assert!(w.is_passable(door));
        bot.light(&mut w);
        let torch = w.carried_light().unwrap();
        assert!(!w.is_passable(door));
        assert!(bot.route(&w, |p| p == outside).is_none());
        bot.leave_dark_vault(&mut w);
        assert_eq!(w.player().pos, outside);
        assert_eq!(w.carried_light(), Some(torch));
        assert!(!w.is_passable(door));
    }
}
