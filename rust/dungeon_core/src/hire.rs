//! Hired help: the hands a looter pays by the day at the hiring post.
//!
//! A torchbearer carries the light, a porter the load, a digger works
//! beside the looter or alone, a lore-reader reads what the old people
//! cut in stone, and a man-at-arms fights. Each is one more pair of
//! boots for the dead to hear, each has a nerve that can break, and
//! each has kin at the camp who are owed if they do not come back.
//!
//! What each is paid and can do is in `data/camp.ron`; what they say is
//! in `data/text/hired.ron` and `data/text/camp.ron`.

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::camp::{silver, Deal, Offer, Stage};
use crate::check::{self, Difficulty, Modifier};
use crate::combat::{self, CreatureStats};
use crate::container::ContainerId;
use crate::data::data;
use crate::entity::{ItemId, ItemLocation, OpenState, StructureId, StructureKind};
use crate::faction::pick;
use crate::geom::{Dir8, GridPos};
use crate::noise::{loud, Sound};
use crate::rules::{Attribute, Character, Skill};
use crate::task::Job;
use crate::text::text;
use crate::world::{Event, World};
use crate::wound::{self, Hurt, Severity};

/// How near a hand must be to hear an order.
pub const EARSHOT: u32 = 10;
/// How near a hand must be to lend a hand, read, or stop the bleeding.
pub const AT_HAND: u32 = 3;
/// Dread from seeing a hired hand die.
pub const DEATH_DREAD: i32 = 3;
/// Turns a hand that has broken is still to be seen running.
const RUNS_FOR: u64 = 6;
/// How far a digger looks for work when told to dig.
const DIG_REACH: u32 = 6;
/// The pack of one who carries, in cells.
const PACK: (u32, u32) = (8, 6);
/// The jobs a digger's own pickaxe and shovel answer.
const DIGGING: [Job; 4] = [
    Job::BreakCapstone,
    Job::BreakWall,
    Job::ClearRubble,
    Job::DigOut,
];

/// What a hand is hired as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trade {
    Torchbearer,
    Porter,
    Digger,
    LoreReader,
    ManAtArms,
}

impl Trade {
    pub const ALL: [Trade; 5] = [
        Self::Torchbearer,
        Self::Porter,
        Self::Digger,
        Self::LoreReader,
        Self::ManAtArms,
    ];

    /// Their row in `data/camp.ron`.
    pub fn def(self) -> &'static HireDef {
        &data().camp.hired.hands[self as usize]
    }

    pub fn name(self) -> &'static str {
        &self.def().name
    }

    pub fn kind(self) -> ActorKind {
        match self {
            Self::Torchbearer => ActorKind::Torchbearer,
            Self::Porter => ActorKind::Porter,
            Self::Digger => ActorKind::Digger,
            Self::LoreReader => ActorKind::LoreReader,
            Self::ManAtArms => ActorKind::ManAtArms,
        }
    }
}

impl ActorKind {
    /// The trade of a hired hand's kind.
    pub fn trade(self) -> Option<Trade> {
        Some(match self {
            Self::Torchbearer => Trade::Torchbearer,
            Self::Porter => Trade::Porter,
            Self::Digger => Trade::Digger,
            Self::LoreReader => Trade::LoreReader,
            Self::ManAtArms => Trade::ManAtArms,
            _ => return None,
        })
    }
}

/// One kind of hired hand.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HireDef {
    pub id: Trade,
    pub name: String,
    pub description: String,
    /// Silver a day.
    pub pay: u32,
    /// Their part of what the fence pays, in percent.
    pub share: u32,
    /// What they carry, in stones.
    pub carries: u32,
    pub toil: u8,
    pub lore: u8,
    pub healing: u8,
    pub fights: bool,
    /// The camp must have come this far before they hire on.
    pub stage: Stage,
    pub stats: CreatureStats,
}

/// The hiring post's terms.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HireData {
    pub most: u32,
    pub overnight: u32,
    pub kin_days: u32,
    pub shunned: u32,
    pub proven: u32,
    pub lost_in: u32,
    pub scavenger_pay: u32,
    pub scavenger_runs: u32,
    pub hands: Vec<HireDef>,
}

impl HireData {
    pub fn check(&self, file: &str) -> Result<(), String> {
        let bad = |what: String| Err(format!("data/{file}: hired: {what}"));
        if self.hands.iter().map(|h| h.id).collect::<Vec<_>>() != Trade::ALL {
            return bad("one row for each trade, in order".into());
        }
        if self.most == 0 || self.lost_in == 0 || self.scavenger_runs == 0 {
            return bad("most, lost_in and scavenger_runs are at least 1".into());
        }
        for h in &self.hands {
            if h.pay == 0 || h.stats.hits == 0 || h.stats.morale.is_none() {
                return bad(format!("{}: pay, hits and morale must be given", h.name));
            }
            if h.share >= 100 {
                return bad(format!("{}: a share is a part, in percent", h.name));
            }
        }
        Ok(())
    }
}

/// What a hand has been told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Order {
    Follow,
    /// Stay where they stand.
    Wait,
    /// Take the tile the looter stands on and keep it.
    Hold,
    /// Set to the nearest thing a pick or a shovel would shift.
    Dig,
    /// Hold the pack open.
    Carry,
    GoHome,
}

impl Order {
    pub const ALL: [Order; 6] = [
        Self::Follow,
        Self::Wait,
        Self::Hold,
        Self::Dig,
        Self::Carry,
        Self::GoHome,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Follow => "follow me",
            Self::Wait => "wait here",
            Self::Hold => "hold this spot",
            Self::Dig => "dig that",
            Self::Carry => "carry this",
            Self::GoHome => "go back to camp",
        }
    }
}

/// How things stand with a hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lot {
    /// At the post, to be hired.
    Roll,
    /// Out with the looter.
    Out,
    /// Nerve gone, and running.
    Broken,
    /// Sent back, and waiting at the camp with what they carry.
    Home,
    /// Ran, and reached the camp.
    Fled,
    /// Ran, and was not seen again; the camp has not yet said so.
    Lost,
    Dead,
    /// No longer anyone the post knows.
    Gone,
}

/// Somebody who hires on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hand {
    pub name: String,
    pub trade: Trade,
    /// Expeditions come back from.
    pub trips: u32,
    pub lot: Lot,
    pub actor: Option<ActorId>,
    pub order: Order,
    /// Where they wait, or the spot they hold.
    pub post: Option<GridPos>,
    /// What they are digging at.
    pub job: Option<StructureId>,
    pub pack: Option<ContainerId>,
    /// Tenths of silver a day. Zero for a negotiated share instead of wages.
    pub wage: u32,
    /// The day that was paid for.
    pub day: u32,
    /// Hired away from the post for one expedition, with no kin at camp.
    pub stray: bool,
    /// Their nerve has been tried by the sight of something bad.
    pub(crate) tested: bool,
    /// And by the way down past what was agreed.
    pub(crate) deep: bool,
    pub(crate) broke_at: u64,
    /// Means to run off with the pack.
    pub(crate) faithless: bool,
    /// Has tried to stop the looter's bleeding this time.
    pub(crate) tried: bool,
}

/// What the world remembers of hired help.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hire {
    pub hands: Vec<Hand>,
    /// Owed at the hiring post, in tenths of silver.
    pub owed: u32,
    /// Visits for which nobody will hire on.
    pub shunned: u32,
    /// The ways between levels the looter last took: from, to.
    pub(crate) came_by: Vec<(GridPos, GridPos)>,
    pub(crate) was_at: Option<GridPos>,
    /// Serious wounds the looter had when last looked at.
    pub(crate) wounds: u32,
    /// Those with a share in what the fence pays this visit.
    pub(crate) sharing: Vec<usize>,
    /// Scavengers who would not carry.
    pub(crate) refused: Vec<ActorId>,
}

/// A line of the orders list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderRow {
    pub hand: u8,
    pub order: Order,
    pub label: String,
    pub live: bool,
    pub note: String,
}

/// What a hand must roll on a d6 to get clear of a trap.
pub const TRAP_DODGE: i32 = 4;

fn fill(line: &str, name: &str) -> String {
    line.replace("{name}", name)
}

impl World {
    // ---- who there is ----------------------------------------------------

    pub fn hire(&self) -> &Hire {
        &self.hire
    }

    /// The hand an actor is, if they are out with the looter.
    pub fn hand_of(&self, id: ActorId) -> Option<usize> {
        if self.hire.hands.is_empty() {
            return None;
        }
        self.hire
            .hands
            .iter()
            .position(|h| h.actor == Some(id) && matches!(h.lot, Lot::Out | Lot::Broken))
    }

    /// Those out with the looter with their nerve whole.
    pub fn hands_out(&self) -> Vec<usize> {
        self.hire
            .hands
            .iter()
            .enumerate()
            .filter(|(_, h)| h.lot == Lot::Out && h.actor.is_some())
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn hand_pos(&self, h: usize) -> Option<GridPos> {
        self.hire.hands[h].actor.map(|a| self.actor(a).pos)
    }

    /// Whether a hand is on the looter's level and within so many tiles.
    pub(crate) fn hand_within(&self, h: usize, tiles: u32) -> bool {
        let here = self.player().pos;
        self.hand_pos(h)
            .is_some_and(|p| p.level == here.level && p.distance(here) <= tiles)
    }

    /// One of the camp's own who came along for a reason: never hired from
    /// the post, and not counted among the hired.
    fn is_own_hand(&self, h: usize) -> bool {
        self.is_vergevil_hand(h) || self.is_hild_hand(h)
    }

    /// How many a looter can keep in hand: half their Empathy, rounded
    /// up, and never more than the post allows.
    pub fn hire_limit(&self) -> u32 {
        let empathy = self.player().character.skill(Skill::Empathy) as u32;
        empathy.div_ceil(2).clamp(1, data().camp.hired.most)
    }

    fn is_proven(&self, h: usize) -> bool {
        self.hire.hands[h].trips >= data().camp.hired.proven
    }

    /// The one of a trade the post would send: whoever has been out
    /// most often.
    fn on_the_roll(&self, trade: Trade) -> Option<usize> {
        self.hire
            .hands
            .iter()
            .enumerate()
            .filter(|(i, h)| {
                Some(*i) != self.guests.fighter
                    && !self.is_own_hand(*i)
                    && h.lot == Lot::Roll
                    && h.trade == trade
                    && !h.stray
            })
            .max_by_key(|(_, h)| h.trips)
            .map(|(i, _)| i)
    }

    /// A day's pay, in tenths of silver: a silver less for a proven
    /// hand, after a feast, and for a looter the camp tells stories of.
    pub fn wage(&self, trade: Trade) -> u32 {
        self.hand_wage(trade, self.on_the_roll(trade))
    }

    pub(crate) fn hand_wage(&self, trade: Trade, hand: Option<usize>) -> u32 {
        let proven = hand.is_some_and(|h| self.is_proven(h));
        let off = proven as u32 + self.camp.feast as u32 + self.camp.legend as u32;
        (trade.def().pay.saturating_sub(off)).max(1) * 10
    }

    /// The day it is, counted from dawn to dawn.
    pub(crate) fn day(&self) -> u32 {
        (self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32
    }

    /// A free cell at or near a place.
    pub(crate) fn free_near(&self, at: GridPos, reach: i32) -> Option<GridPos> {
        self.free_near_where(at, reach, |_| true)
    }

    /// A free cell at or near a place that is also as asked.
    pub(crate) fn free_near_where(
        &self,
        at: GridPos,
        reach: i32,
        asked: impl Fn(GridPos) -> bool,
    ) -> Option<GridPos> {
        (1..=reach)
            .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy, r))))
            .filter(|(dx, dy, r)| dx.abs().max(dy.abs()) == *r)
            .map(|(dx, dy, _)| at.offset(dx, dy))
            .find(|p| {
                asked(*p)
                    && self.creature_can_enter(*p)
                    && crate::path::line_clear((at.x, at.y), (p.x, p.y), |x, y| {
                        !self.is_passable(GridPos::new(at.level, x, y))
                    })
            })
    }

    // ---- at the post -----------------------------------------------------

    // A hand sent home no longer occupies a party slot but still earns a cut.
    pub(crate) fn can_promise_share(&self, rate: u32) -> bool {
        let promised: u32 = self
            .hire
            .hands
            .iter()
            .enumerate()
            .filter(|(_, hand)| matches!(hand.lot, Lot::Out | Lot::Home | Lot::Broken))
            .map(|(h, _)| self.hand_share(h))
            .sum();
        promised + rate < 100
    }

    /// A hand's part of a sale, in percent. One who came for neither wage
    /// nor share has none.
    pub(crate) fn hand_share(&self, h: usize) -> u32 {
        let hand = &self.hire.hands[h];
        let usual = if hand.wage > 0 {
            hand.trade.def().share
        } else {
            0
        };
        self.loot_shares.get(&h).copied().unwrap_or(usual)
    }

    /// A private arrangement still counts against the same company limit.
    pub(crate) fn hire_refusal(&self, trade: Trade) -> Option<String> {
        self.contract_refusal(trade, true)
    }

    pub(crate) fn contract_refusal(&self, trade: Trade, require_stage: bool) -> Option<String> {
        let t = &text().hired;
        let limit = self.hire_limit();
        if self.hire.owed > 0 {
            Some(t.refuse_debt[0].clone())
        } else if self.hire.shunned > 0 {
            Some(t.refuse_shunned[0].clone())
        } else if require_stage && self.camp_stage() < trade.def().stage {
            Some(t.refuse_stage[0].clone())
        } else if self
            .hands_out()
            .into_iter()
            .filter(|h| !self.is_own_hand(*h))
            .count() as u32
            >= limit
            || !self.can_promise_share(trade.def().share)
        {
            Some(t.refuse_count[0].replace("{n}", &limit.to_string()))
        } else {
            None
        }
    }

    /// What the hiring post offers.
    pub(crate) fn hire_offers(&self) -> Vec<Offer> {
        let funds = self.funds();
        let mut out = Vec::new();
        if self.hire.owed > 0 {
            out.push(Offer {
                label: "Pay what is owed at the post".into(),
                price: Some(self.hire.owed),
                deal: Deal::Settle,
                live: funds >= self.hire.owed,
                note: if funds >= self.hire.owed {
                    "Wages for nights out, and what the kin of the dead are due.".into()
                } else {
                    "You cannot pay for it.".into()
                },
            });
        }
        for trade in Trade::ALL {
            let def = trade.def();
            let known = self.on_the_roll(trade);
            let price = self.wage(trade);
            let refuse = self
                .hire_refusal(trade)
                .or_else(|| (funds < price).then(|| "You cannot pay for it.".into()));
            let label = match known {
                Some(h) if self.is_proven(h) => {
                    format!("Hire {}, a proven {}", self.hire.hands[h].name, def.name)
                }
                Some(h) => format!("Hire {}, a {}", self.hire.hands[h].name, def.name),
                None => format!("Hire a {}", def.name),
            };
            out.push(Offer {
                label,
                price: Some(price),
                deal: Deal::Hire(trade),
                live: refuse.is_none(),
                note: refuse.unwrap_or_else(|| format!("By the day. {}", def.description)),
            });
        }
        out
    }

    /// Puts a hand on the map beside the looter.
    pub(crate) fn muster_hand(&mut self, h: usize) -> bool {
        let Some(at) = self.free_near(self.player().pos, 4) else {
            return false;
        };
        let hand = &self.hire.hands[h];
        let (kind, name) = (hand.trade.kind(), hand.name.clone());
        let Some(id) = self.spawn_actor(kind, at) else {
            return false;
        };
        self.dress_hand(id, name);
        self.hire.hands[h].actor = Some(id);
        true
    }

    /// Makes an actor one of the looter's own: known, and not to be
    /// stirred by sounds.
    fn dress_hand(&mut self, id: ActorId, name: String) {
        let actor = &mut self.actors[id.0 as usize];
        actor.name = name;
        actor.mind.state = State::Guarding;
        actor.mind.rest = State::Guarding;
        actor.revealed = true;
        actor.glanced = true;
        actor.met = true;
        actor.parked = false;
        actor.hits_taken = 0;
    }

    /// A new hand, at the post or for a single expedition.
    pub(crate) fn new_hand(&mut self, name: String, trade: Trade, wage: u32) -> usize {
        self.hire.hands.push(Hand {
            name,
            trade,
            trips: 0,
            lot: Lot::Roll,
            actor: None,
            order: Order::Follow,
            post: None,
            job: None,
            pack: None,
            wage,
            day: 0,
            stray: false,
            tested: false,
            deep: false,
            broke_at: 0,
            faithless: false,
            tried: false,
        });
        self.hire.hands.len() - 1
    }

    pub(crate) fn sign_burglar(
        &mut self,
        id: ActorId,
        name: String,
        trade: Trade,
        wage: u32,
        events: &mut Vec<Event>,
    ) -> usize {
        let h = self.new_hand(name.clone(), trade, wage);
        self.hire.hands[h].actor = Some(id);
        self.hire.hands[h].stray = true;
        self.actors[id.0 as usize].kind = trade.kind();
        let hits = self.actor(id).hits_taken;
        self.dress_hand(id, name);
        self.actors[id.0 as usize].hits_taken = hits;
        self.start_contract(h, wage, events);
        h
    }

    /// The trainer returns to her own pitch, never to the anonymous list.
    pub(crate) fn hire_fighter(&mut self, wage: u32, events: &mut Vec<Event>) -> bool {
        let h = match self.guests.fighter {
            Some(h) => h,
            None => {
                let h = self.new_hand(
                    crate::text::text().term("fighter").into(),
                    Trade::ManAtArms,
                    wage,
                );
                self.guests.fighter = Some(h);
                h
            }
        };
        if !self.muster_hand(h) {
            return false;
        }
        self.start_contract(h, wage, events);
        true
    }

    /// Hires one of a trade at the post.
    pub(crate) fn hire_hand(&mut self, trade: Trade, events: &mut Vec<Event>) -> bool {
        let wage = self.wage(trade);
        let h = match self.on_the_roll(trade) {
            Some(h) => h,
            None => {
                let name = self.living_name();
                self.new_hand(name, trade, wage)
            }
        };
        if !self.muster_hand(h) {
            events.push(Event::Message(
                "There is no room for them to stand by you.".into(),
            ));
            return false;
        }
        self.start_contract(h, wage, events);
        true
    }

    pub(crate) fn start_contract(&mut self, h: usize, wage: u32, events: &mut Vec<Event>) {
        let trade = self.hire.hands[h].trade;
        let pack = match (self.hire.hands[h].pack, trade.def().carries) {
            (Some(pack), _) => Some(pack),
            (None, 0) => None,
            (None, _) => self.new_container(Some(PACK)),
        };
        let day = self.day();
        let hand = &mut self.hire.hands[h];
        hand.lot = Lot::Out;
        hand.order = Order::Follow;
        hand.post = None;
        hand.job = None;
        hand.pack = pack;
        hand.wage = wage;
        hand.day = day;
        hand.tested = false;
        hand.deep = false;
        hand.tried = false;
        if wage == 0 {
            return;
        }
        let name = hand.name.clone();
        self.pay(wage, events);
        let line = pick(&mut self.play_rng, &text().hired.hired)
            .replace("{trade}", trade.name())
            .replace("{price}", &silver(wage));
        events.push(Event::Message(fill(&line, &name)));
        let own = self.field_words(h);
        let line = pick(&mut self.play_rng, &own.hired);
        events.push(Event::Message(format!("\"{line}\"")));
        events.push(Event::Paid);
    }

    /// Pays what is owed at the post.
    pub(crate) fn settle_hire(&mut self, events: &mut Vec<Event>) {
        let owed = self.hire.owed;
        if owed == 0 || !self.pay(owed, events) {
            return;
        }
        self.hire.owed = 0;
        let line = pick(&mut self.play_rng, &text().hired.settled);
        events.push(Event::Message(line.replace("{price}", &silver(owed))));
        events.push(Event::Paid);
    }

    /// Each share is a percentage of the same gross sale, in tenths of silver.
    pub(crate) fn sale_shares(
        &self,
        price: u32,
        item: Option<ItemId>,
    ) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.hire.sharing.iter().filter_map(move |&h| {
            let rate = self
                .loot_shares
                .get(&h)
                .copied()
                .unwrap_or(self.hire.hands[h].trade.def().share);
            let price = item.map_or(price, |id| self.unpaid_price(h, id, price));
            let cut = (u64::from(price) * u64::from(rate) / 100) as u32;
            (cut > 0).then_some((h, cut))
        })
    }

    /// Split the proceeds before handing over coins. A full pack cannot
    /// leave a partner unpaid or draw their cut out of the player's savings.
    pub(crate) fn earn_sale(&mut self, price: u32, item: Option<ItemId>, events: &mut Vec<Event>) {
        let mut net = price;
        for (h, cut) in self.sale_shares(price, item).collect::<Vec<_>>() {
            net -= cut;
            let name = &self.hire.hands[h].name;
            let message = if let Some(&rate) = self.loot_shares.get(&h) {
                crate::burglars::share_notice(name, rate, Some(cut))
            } else {
                let line = pick(&mut self.play_rng, &text().hired.share);
                fill(&line, name).replace("{price}", &silver(cut))
            };
            events.push(Event::Message(message));
        }
        self.earn(net, events);
    }

    // ---- the trail -------------------------------------------------------

    /// Sets what a hand carried down at the looter's feet.
    fn unload(&mut self, h: usize) -> usize {
        let Some(pack) = self.hire.hands[h].pack else {
            return 0;
        };
        let at = self.player().pos;
        let items: Vec<_> = self.container(pack).items();
        for (item, _, _) in &items {
            self.detach(*item);
            self.reattach(*item, ItemLocation::Ground(at), None);
        }
        items.len()
    }

    /// Whatever a hand carried is gone with them.
    fn lose_pack(&mut self, h: usize) {
        let Some(pack) = self.hire.hands[h].pack else {
            return;
        };
        for (item, _, _) in self.container(pack).items() {
            self.destroy_item(item);
        }
    }

    /// Takes a hand off the map.
    fn hand_leaves(&mut self, h: usize) {
        if let Some(id) = self.hire.hands[h].actor.take() {
            self.actors[id.0 as usize].alive = false;
        }
    }

    /// The looter has walked the trail: the hands come home with them
    /// and are paid off, or set out beside them.
    pub(crate) fn hired_travel(
        &mut self,
        to_camp: bool,
        voices: &[&'static crate::temperament::FieldWords],
        events: &mut Vec<Event>,
    ) {
        let d = &data().camp.hired;
        let t = &text().hired;
        let say = |w: &mut World,
                   events: &mut Vec<Event>,
                   lines: &[String],
                   name: &str,
                   price: u32,
                   n: u32| {
            let line = pick(&mut w.play_rng, lines);
            events.push(Event::Message(
                fill(&line, name)
                    .replace("{price}", &silver(price))
                    .replace("{n}", &n.to_string()),
            ));
        };
        if !to_camp {
            self.goods = Default::default();
            // End last visit's claims, keeping any new contracts signed in camp.
            self.loot_shares.retain(|&h, _| {
                matches!(self.hire.hands[h].lot, Lot::Out | Lot::Home | Lot::Broken)
            });
            self.hire.sharing.clear();
            self.retain_silver_partners();
            if self.hire.owed > 0 {
                self.hire.shunned = d.shunned;
                let owed = self.hire.owed;
                say(self, events, &t.unpaid, "", owed, 0);
            }
            for h in self.hands_out() {
                let (Some(id), Some(at)) = (
                    self.hire.hands[h].actor,
                    self.free_near(self.player().pos, 5),
                ) else {
                    continue;
                };
                let actor = &mut self.actors[id.0 as usize];
                actor.pos = at;
                actor.next_time = self.time;
            }
            return;
        }
        self.bring_goods_home();
        self.hire.shunned = self.hire.shunned.saturating_sub(1);
        self.hire.came_by.clear();
        let today = self.day();
        for (h, own) in voices.iter().enumerate() {
            let hand = &self.hire.hands[h];
            let (name, lot, stray) = (hand.name.clone(), hand.lot, hand.stray);
            // One who was still running when the looter left has the
            // same chance of getting home as any who run.
            let lot = match lot {
                Lot::Broken if self.play_rng.below_incl(d.lost_in - 1) == 0 => Lot::Lost,
                Lot::Broken => Lot::Fled,
                other => other,
            };
            match lot {
                Lot::Out | Lot::Home => {
                    let days = today.saturating_sub(self.hire.hands[h].day);
                    if days > 0 && lot == Lot::Out && hand.wage > 0 {
                        let extra = self.hire.hands[h].wage * d.overnight * days;
                        self.hire.owed += extra;
                        say(self, events, &t.overnight, &name, extra, days);
                    }
                    let carried = self.unload(h);
                    say(self, events, &t.comes_home, &name, 0, 0);
                    if carried > 0 {
                        let line = pick(&mut self.play_rng, &own.content);
                        events.push(Event::Message(format!("\"{line}\"")));
                    }
                    self.hand_leaves(h);
                    let hand = &mut self.hire.hands[h];
                    hand.trips += 1;
                    hand.lot = if stray { Lot::Gone } else { Lot::Roll };
                    let trips = hand.trips;
                    if let Some(&rate) = self.loot_shares.get(&h) {
                        self.hire.sharing.push(h);
                        events.push(Event::Message(crate::burglars::share_notice(
                            &name, rate, None,
                        )));
                    } else if hand.trade.def().share > 0 && hand.wage > 0 && !stray {
                        self.hire.sharing.push(h);
                    }
                    if trips == d.proven && !stray && !self.is_own_hand(h) {
                        say(self, events, &t.proven, &name, 0, trips);
                    }
                }
                Lot::Fled => {
                    self.unload(h);
                    self.hand_leaves(h);
                    say(self, events, &t.came_back, &name, 0, 0);
                    self.hire.hands[h].lot = if stray { Lot::Gone } else { Lot::Roll };
                }
                Lot::Lost => {
                    self.lose_pack(h);
                    self.hand_leaves(h);
                    say(self, events, &t.never_seen, &name, 0, 0);
                    self.missing_crew_hand(h);
                    self.hire.hands[h].lot = Lot::Gone;
                }
                Lot::Roll | Lot::Broken | Lot::Dead | Lot::Gone => {}
            }
        }
        self.loot_shares
            .retain(|h, _| self.hire.sharing.contains(h));
        self.retain_silver_partners();
    }

    // ---- orders ----------------------------------------------------------

    /// What can be said to the hands in earshot.
    pub fn order_rows(&self) -> Vec<OrderRow> {
        let mut rows = self.available_orders();
        if let Some((h, stats)) = self.fighter_orders() {
            for row in rows.iter_mut().filter(|row| row.hand as usize == h) {
                if !row.note.is_empty() {
                    row.note.push('\n');
                }
                row.note.push_str(&stats);
            }
        }
        rows
    }

    // Keep stat lines out of the log when an order cannot be followed.
    fn available_orders(&self) -> Vec<OrderRow> {
        let mut out = Vec::new();
        for h in self.hands_out() {
            if !self.hand_within(h, EARSHOT) {
                continue;
            }
            let hand = &self.hire.hands[h];
            let def = hand.trade.def();
            let beside = self.hand_within(h, 1);
            for order in Order::ALL {
                let fits = match order {
                    Order::Follow | Order::Wait | Order::GoHome => true,
                    Order::Hold => def.fights,
                    Order::Dig => def.toil > 0,
                    Order::Carry => hand.pack.is_some(),
                };
                if !fits {
                    continue;
                }
                let (live, note) = match order {
                    Order::Carry if !beside => (false, "They are not beside you.".to_string()),
                    Order::Carry => {
                        let pack = hand.pack.expect("those who carry have a pack");
                        (
                            true,
                            format!(
                                "{} of {} stones carried.",
                                crate::carry::stones(self.pack_weight(pack)),
                                self.pack_limit(pack).unwrap_or(0) / 10
                            ),
                        )
                    }
                    Order::Dig if self.dig_for(h).is_none() => (
                        false,
                        "Nothing near that a pick or a shovel would shift.".to_string(),
                    ),
                    o if o == hand.order => (false, "They are doing that now.".to_string()),
                    Order::Hold => (true, "They take the tile you stand on.".to_string()),
                    Order::GoHome => (
                        true,
                        "With what they carry. They are paid off at the camp.".to_string(),
                    ),
                    _ => (true, String::new()),
                };
                out.push(OrderRow {
                    hand: h as u8,
                    order,
                    label: format!("{}, {}: {}", hand.name, def.name, order.label()),
                    live,
                    note,
                });
            }
        }
        out
    }

    /// The nearest thing a digger's tools would shift.
    fn dig_for(&self, h: usize) -> Option<(StructureId, Job)> {
        let here = self.hand_pos(h)?;
        self.structures
            .iter()
            .enumerate()
            .filter(|(_, st)| {
                st.state == OpenState::Closed
                    && !st.gone
                    && !st.hidden
                    && st.pos.level == here.level
                    && st.pos.distance(here) <= DIG_REACH
            })
            .filter_map(|(i, st)| {
                let job = crate::task::answers(st.kind)
                    .iter()
                    .copied()
                    .find(|j| DIGGING.contains(j))?;
                Some((st.pos.distance(here), StructureId(i as u32), job))
            })
            .min_by_key(|(far, id, _)| (*far, id.0))
            .map(|(_, id, job)| (id, job))
    }

    /// An order: a talk action, two turns and as loud as talk is.
    pub(crate) fn player_order(&mut self, h: u8, order: Order, events: &mut Vec<Event>) -> u32 {
        let row = self
            .available_orders()
            .into_iter()
            .find(|r| r.hand == h && r.order == order);
        let Some(row) = row else {
            events.push(Event::Message("There is nobody to tell.".into()));
            return cost::FREE;
        };
        if !row.live {
            events.push(Event::Message(row.note));
            return cost::FREE;
        }
        let h = h as usize;
        let t = &text().hired;
        let name = self.hire.hands[h].name.clone();
        let here = self.player().pos;
        let mut thing = String::new();
        let lines = match order {
            Order::Follow => &t.follow,
            Order::Wait => {
                self.hire.hands[h].post = self.hand_pos(h);
                &t.wait
            }
            Order::Hold => {
                self.hire.hands[h].post = Some(here);
                &t.hold
            }
            Order::Dig => {
                let Some((id, _)) = self.dig_for(h) else {
                    return cost::FREE;
                };
                thing = self.structure(id).kind.name().to_string();
                self.hire.hands[h].job = Some(id);
                &t.dig
            }
            Order::Carry => {
                let line = pick(&mut self.play_rng, &t.carry);
                events.push(Event::Message(fill(&line, &name)));
                events.extend(self.hire.hands[h].pack.map(Event::ContainerOpened));
                return cost::FREE;
            }
            Order::GoHome => {
                if self
                    .threat_near(self.hand_pos(h).unwrap_or(here), EARSHOT)
                    .is_some()
                {
                    let line = pick(&mut self.play_rng, &t.wont_go);
                    events.push(Event::Message(fill(&line, &name)));
                    return cost::FREE;
                }
                &t.go_home
            }
        };
        self.hire.hands[h].order = order;
        let line = pick(&mut self.play_rng, lines);
        events.push(Event::Message(
            fill(&line, &name).replace("{thing}", &thing),
        ));
        self.talked(here, 2, events)
    }

    /// Walking into a hand changes places with them.
    pub(crate) fn swap_with_hand(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let h = self.hand_of(id)?;
        let spent = self.swap_places(id, events);
        let line = pick(&mut self.play_rng, &text().hired.swap);
        events.push(Event::Message(fill(&line, &self.hire.hands[h].name)));
        Some(spent)
    }

    /// The looter and someone beside them change places: a step.
    pub(crate) fn swap_places(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let (mine, theirs) = (self.player().pos, self.actor(id).pos);
        self.actors[id.0 as usize].pos = mine;
        self.player_mut().pos = theirs;
        events.push(Event::ActorMoved {
            actor: id,
            from: theirs,
            to: mine,
        });
        events.push(Event::ActorMoved {
            actor: ActorId::PLAYER,
            from: mine,
            to: theirs,
        });
        cost::STEP
    }

    // ---- what they carry -------------------------------------------------

    /// The hand whose pack a storage is.
    fn pack_of(&self, c: ContainerId) -> Option<usize> {
        if self.hire.hands.is_empty() {
            return None;
        }
        self.hire
            .hands
            .iter()
            .position(|h| h.pack == Some(c) && h.lot == Lot::Out)
    }

    /// Where a hand's pack is: on their back.
    pub fn pack_pos(&self, c: ContainerId) -> Option<GridPos> {
        match self.bags_of(c) {
            Some(i) => self.beast_at(i),
            None => self.pack_of(c).and_then(|h| self.hand_pos(h)),
        }
    }

    /// Whether the looter can lay hands on a hand's pack: they must be
    /// standing beside it.
    pub fn pack_in_reach(&self, c: ContainerId) -> bool {
        self.pack_of(c).is_some_and(|h| self.hand_within(h, 1))
            || self.bags_of(c).is_some_and(|i| self.bags_in_reach(i))
    }

    /// What a hand's pack will take, in tenths of a stone.
    pub fn pack_limit(&self, c: ContainerId) -> Option<u32> {
        self.pack_of(c)
            .map(|h| self.hire.hands[h].trade.def().carries * 10)
            .or_else(|| Some(self.bags_limit(self.bags_of(c)?)))
    }

    pub fn pack_weight(&self, c: ContainerId) -> u32 {
        self.container(c)
            .items()
            .into_iter()
            .map(|(i, _, _)| self.loaded_weight(i))
            .sum()
    }

    pub(crate) fn exceeds_pack_limit(&self, c: ContainerId, item: crate::entity::ItemId) -> bool {
        self.pack_limit(c).is_some_and(|limit| {
            self.item(item).location != ItemLocation::Container(c)
                && self.pack_weight(c) + self.loaded_weight(item) > limit
        })
    }

    /// Whether one more thing would be more than a hand agreed to carry.
    pub(crate) fn pack_refuses(
        &mut self,
        c: ContainerId,
        item: crate::entity::ItemId,
        events: &mut Vec<Event>,
    ) -> bool {
        if !self.exceeds_pack_limit(c, item) {
            return false;
        }
        if let Some(i) = self.bags_of(c) {
            events.push(Event::Message(self.beast_refuses(i)));
            return true;
        }
        let h = self.pack_of(c).expect("a pack with a limit is a hand's");
        let line = pick(&mut self.play_rng, &text().hired.full);
        events.push(Event::Message(fill(&line, &self.hire.hands[h].name)));
        true
    }

    // ---- what they are good for ------------------------------------------

    /// Where the torchbearers' torches burn.
    pub fn hired_lights(&self) -> Vec<GridPos> {
        self.hands_out()
            .into_iter()
            .filter(|h| self.hire.hands[*h].trade == Trade::Torchbearer)
            .filter_map(|h| self.hand_pos(h))
            .collect()
    }

    /// A hand close enough to help with a job: +1.
    pub(crate) fn helper_modifier(&self) -> Option<Modifier> {
        let h = self
            .hands_out()
            .into_iter()
            .find(|h| self.hand_within(*h, AT_HAND))?;
        let line = &text().hired.helps[0];
        Some(Modifier::new(fill(line, &self.hire.hands[h].name), 1))
    }

    /// A digger at the looter's side: every second turn of toil counts
    /// twice, so the job takes two thirds of the time.
    pub(crate) fn digger_lends(&self, job: Job) -> u32 {
        let beside = job.spec().skill == Skill::Toil
            && self.hands_out().into_iter().any(|h| {
                let hand = &self.hire.hands[h];
                hand.trade.def().toil > 0
                    && matches!(hand.order, Order::Follow | Order::Wait)
                    && self.hand_within(h, AT_HAND)
            });
        (beside && self.turn() % 2 == 1) as u32
    }

    /// A lore-reader at hand reads what the looter cannot: their Lore
    /// stands in for the looter's where it is the better.
    pub(crate) fn lore_modifier(&self) -> Option<Modifier> {
        let own = self.player().character.skill(Skill::Lore);
        let (h, lore) = self
            .hands_out()
            .into_iter()
            .filter(|h| self.hand_within(*h, AT_HAND))
            .map(|h| (h, self.hire.hands[h].trade.def().lore))
            .max_by_key(|(_, lore)| *lore)?;
        (lore > own).then(|| {
            Modifier::new(
                fill(&text().hired.reads[0], &self.hire.hands[h].name),
                (lore - own) as i32,
            )
        })
    }

    // ---- nerve -----------------------------------------------------------

    pub(crate) fn hand_morale(&self, kind: ActorKind, h: Option<usize>) -> i32 {
        kind.stats().and_then(|s| s.morale).unwrap_or(7)
            + h.is_some_and(|h| self.is_proven(h)) as i32
    }

    /// Tries a hand's nerve: two dice over their morale and they run.
    /// Returns whether they hold.
    pub(crate) fn hand_nerve(&mut self, h: usize, events: &mut Vec<Event>) -> bool {
        // He has lain next to worse, and would not leave anybody; and she
        // would have to go up by herself.
        if self.is_own_hand(h) || self.has_on(crate::ItemKind::HearthRing) {
            return true;
        }
        let hand = &self.hire.hands[h];
        let Some(id) = hand.actor.filter(|_| hand.lot == Lot::Out) else {
            return true;
        };
        let name = hand.name.clone();
        let morale = self.hand_morale(self.actor(id).kind, Some(h));
        let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6);
        let lines = self.field_words(h);
        if roll <= morale {
            let line = pick(&mut self.play_rng, &lines.afraid);
            events.push(Event::Message(format!(
                "{name} holds (morale: rolled {roll} against {morale}). \"{line}\""
            )));
            return true;
        }
        let now = self.time;
        let hand = &mut self.hire.hands[h];
        hand.lot = Lot::Broken;
        hand.broke_at = now;
        hand.job = None;
        let line = pick(&mut self.play_rng, &lines.flees);
        events.push(Event::Message(format!(
            "{name} breaks and runs (morale: rolled {roll} over {morale}). \"{line}\""
        )));
        false
    }

    /// A hunting creature near a place: the nearest, within so many
    /// tiles.
    fn threat_near(&self, at: GridPos, tiles: u32) -> Option<ActorId> {
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.mind.state == State::Hunting
                    && a.pos.level == at.level
                    && a.pos.distance(at) <= tiles
                    && self.hand_of(*id).is_none()
            })
            .min_by_key(|(id, a)| (a.pos.distance(at), id.0))
            .map(|(id, _)| id)
    }

    /// A hand dies: the body lies where it fell with what it carried,
    /// the kin are owed, and the others think again.
    pub(crate) fn hand_dies(&mut self, h: usize, events: &mut Vec<Event>) {
        let hand = &self.hire.hands[h];
        let Some(id) = hand.actor else {
            return;
        };
        let (name, trade, stray, wage) = (hand.name.clone(), hand.trade, hand.stray, hand.wage);
        let t = &text().hired;
        let at = self.actor(id).pos;
        let seen = self.is_visible(at);
        self.actors[id.0 as usize].alive = false;
        events.push(Event::ActorDied(id));
        self.make_noise(at, 0, Sound::BodyFall, id, false, events);
        let line = pick(&mut self.play_rng, &t.falls);
        events.push(Event::Message(fill(&line, &name)));
        if trade == Trade::Torchbearer {
            events.push(Event::Message(t.light_falls[0].clone()));
        }
        // The body, which can rise like any other, and the pack beside it.
        let bare = self.levels[at.level]
            .cell(at.x, at.y)
            .is_some_and(|c| c.structures.is_empty());
        if bare {
            self.spawn_structure(StructureKind::DeadLooter, at);
        }
        if let Some(pack) = self.hire.hands[h].pack {
            for (item, _, _) in self.container(pack).items() {
                self.detach(item);
                self.reattach(item, ItemLocation::Ground(at), None);
            }
        }
        let hand = &mut self.hire.hands[h];
        hand.lot = Lot::Dead;
        hand.actor = None;
        if !stray && wage > 0 {
            let due = wage.max(trade.def().pay * 10) * data().camp.hired.kin_days;
            self.hire.owed += due;
            let line = pick(&mut self.play_rng, &t.kin);
            events.push(Event::Message(
                fill(&line, &name).replace("{price}", &silver(due)),
            ));
        }
        if seen {
            self.add_dread(DEATH_DREAD, events);
        }
        for other in self.hands_out() {
            if self.hand_pos(other).is_some_and(|p| p.level == at.level) {
                self.hand_nerve(other, events);
            }
        }
    }

    // ---- their turn ------------------------------------------------------

    /// A hired hand's turn, if that is what the actor is.
    pub(crate) fn hired_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let h = self.hand_of(id)?;
        Some(self.hand_acts(h, id, events))
    }

    fn hand_acts(&mut self, h: usize, id: ActorId, events: &mut Vec<Event>) -> u32 {
        if self.hire.hands[h].lot == Lot::Broken {
            return self.hand_runs(h, id, events);
        }
        if let Some(spent) = self.hand_in_gas(h, id, events) {
            return spent;
        }
        let here = self.actor(id).pos;
        let player = self.player().pos;
        let hand = &self.hire.hands[h];
        let (trade, order, post) = (hand.trade, hand.order, hand.post);
        let fights = trade.def().fights && !hand.stray;
        // Those who fight strike at what is beside them.
        if fights {
            let foe = self
                .threat_near(here, 1)
                .filter(|f| self.actor(*f).revealed);
            if let Some(foe) = foe {
                self.hand_strikes(h, id, foe, events);
                return cost::STEP;
            }
        }
        match order {
            Order::Follow => {
                if here.level != player.level {
                    return self.hand_takes_the_way(h, id, events);
                }
                // A man-at-arms goes to meet what is coming for the looter.
                if trade == Trade::ManAtArms {
                    if let Some(foe) = self.threat_near(player, 4) {
                        let at = self.actor(foe).pos;
                        return self.step_toward(id, at, events).unwrap_or(cost::WAIT);
                    }
                }
                // The light is carried two tiles behind; the rest keep
                // as close without treading on heels.
                let keep = if trade == Trade::Torchbearer { 2 } else { 1 };
                if here.distance(player) > keep {
                    self.step_toward(id, player, events).unwrap_or(cost::WAIT)
                } else {
                    cost::WAIT
                }
            }
            Order::Wait | Order::Carry => cost::WAIT,
            Order::Hold => match post {
                Some(post) if post != here && post.level == here.level => {
                    self.step_toward(id, post, events).unwrap_or(cost::WAIT)
                }
                _ => cost::WAIT,
            },
            Order::Dig => self.hand_digs(h, id, events),
            Order::GoHome => {
                // Gone the way the looter came, and waiting at the camp.
                self.hand_leaves(h);
                self.hire.hands[h].lot = Lot::Home;
                cost::WAIT
            }
        }
    }

    /// Follows the looter up or down by the way they went.
    fn hand_takes_the_way(&mut self, h: usize, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let way = self
            .hire
            .came_by
            .iter()
            .rev()
            .find(|(from, _)| from.level == here.level)
            .copied();
        let Some((from, to)) = way else {
            return cost::WAIT;
        };
        if here.distance(from) > 1 {
            return self.step_toward(id, from, events).unwrap_or(cost::WAIT);
        }
        // Below the crypts is below what was agreed at the camp.
        if to.level >= crate::maze::MAZE
            && !self.is_lower_cairn_level(to.level)
            && !self.hire.hands[h].deep
        {
            self.hire.hands[h].deep = true;
            let t = &text().hired;
            let name = self.hire.hands[h].name.clone();
            if self.hire.hands[h].trade.def().lore > 0 {
                let hand = &mut self.hire.hands[h];
                hand.order = Order::Wait;
                hand.post = Some(here);
                let line = pick(&mut self.play_rng, &t.below);
                events.push(Event::Message(fill(&line, &name)));
                return cost::WAIT;
            }
            if !self.hand_nerve(h, events) {
                return cost::WAIT;
            }
            let line = pick(&mut self.play_rng, &t.steady);
            events.push(Event::Message(fill(&line, &name)));
        }
        let Some(at) = self.free_near(to, 3) else {
            return cost::WAIT;
        };
        self.actors[id.0 as usize].pos = at;
        events.push(Event::ActorMoved {
            actor: id,
            from: here,
            to: at,
        });
        2 * cost::STEP
    }

    /// One turn of a digger's own work.
    fn hand_digs(&mut self, h: usize, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let name = self.hire.hands[h].name.clone();
        let job = self.hire.hands[h].job.and_then(|s| {
            let st = self.structure(s);
            let job = crate::task::answers(st.kind)
                .iter()
                .copied()
                .find(|j| DIGGING.contains(j))?;
            (st.state == OpenState::Closed && !st.gone && st.pos.level == here.level)
                .then_some((s, job, st.pos))
        });
        let Some((target, job, at)) = job else {
            let hand = &mut self.hire.hands[h];
            hand.job = None;
            hand.order = Order::Follow;
            return cost::WAIT;
        };
        if !here.is_adjacent(at) {
            return self.step_toward(id, at, events).unwrap_or(cost::WAIT);
        }
        if self.structure(target).work_total == 0 {
            let turns = self.task_base_turns(job, target);
            self.structures[target.0 as usize].work_total = turns;
        }
        let (loudness, sound) = crate::task::din_of(job);
        self.make_noise(here, loudness, sound, id, false, events);
        let st = &mut self.structures[target.0 as usize];
        st.work_done += 1;
        if st.work_done >= st.work_total {
            let thing = st.kind.name().to_string();
            self.finish_job(target, job, events);
            let line = pick(&mut self.play_rng, &text().hired.dug);
            events.push(Event::Message(
                fill(&line, &name).replace("{thing}", &thing),
            ));
            let hand = &mut self.hire.hands[h];
            hand.job = None;
            hand.order = Order::Follow;
        }
        cost::WAIT
    }

    /// A hand whose nerve has gone runs from whatever is nearest, and is
    /// soon out of sight for good.
    fn hand_runs(&mut self, h: usize, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let since = self.time.saturating_sub(self.hire.hands[h].broke_at);
        if since >= RUNS_FOR * crate::schedule::TURN || !self.is_visible(here) {
            let d = &data().camp.hired;
            let lost = self.play_rng.below_incl(d.lost_in - 1) == 0;
            self.hand_leaves(h);
            self.hire.hands[h].lot = if lost { Lot::Lost } else { Lot::Fled };
            return cost::WAIT;
        }
        let from = self
            .threat_near(here, 12)
            .map_or(self.player().pos, |t| self.actor(t).pos);
        let step = Dir8::ALL
            .iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                here.offset(dx, dy)
            })
            .filter(|p| self.creature_can_enter(*p))
            .max_by_key(|p| p.distance(from));
        match step.filter(|p| p.distance(from) > here.distance(from)) {
            Some(to) => {
                self.actors[id.0 as usize].pos = to;
                events.push(Event::ActorMoved {
                    actor: id,
                    from: here,
                    to,
                });
                let (sound, loudness) = ActorKind::Porter.step_sound();
                self.make_noise(to, loudness, sound, id, false, events);
                cost::STEP
            }
            None => cost::WAIT,
        }
    }

    // ---- blows -----------------------------------------------------------

    /// A hand strikes at a creature beside them.
    fn hand_strikes(&mut self, h: usize, id: ActorId, foe: ActorId, events: &mut Vec<Event>) {
        let (Some(me), Some(them)) = (self.combat_stats(id), self.combat_stats(foe)) else {
            return;
        };
        let name = self.hire.hands[h].name.clone();
        let trade = self.hire.hands[h].trade;
        let foe_name = self.actor(foe).kind.name();
        let here = self.actor(id).pos;
        self.make_noise(here, loud::FIGHT, Sound::Swing, id, false, events);
        let roll = combat::roll_attack(
            &mut self.play_rng,
            format!("{name} strikes at the {foe_name}"),
            vec![Modifier::new("Attack", me.attack)],
            them.defence,
        );
        let slot = self.record_attack(id, foe, crate::Blow::Strike, &roll, events);
        if !roll.hit {
            return;
        }
        let through = me.damage + 2 * roll.degrees as i32 - them.armour;
        // Plain steel does nothing to a spirit; bone turns half of an
        // edge or a point; stone turns a sword and not a pick.
        let (dealt, why) = if them.traits.spirit {
            (0, " (it passes through)")
        } else if them.traits.stone && trade != Trade::Digger {
            (through - 3, " (3 turned by the stone)")
        } else if them.bone {
            (through / 2, " (halved against bone)")
        } else {
            (through, "")
        };
        let (hits, how) = match wound::classify(dealt, them.threshold) {
            Hurt::None => (0, format!("It glances off the {foe_name}.")),
            Hurt::Graze(_) | Hurt::Light => (1, format!("The {foe_name} is hurt.")),
            Hurt::Serious => (2, format!("The {foe_name} is badly hurt.")),
            Hurt::Mortal => (them.hits, "A killing blow.".to_string()),
        };
        events.push(Event::Message(format!(
            "{name}'s blow does {}{why}. {how}",
            dealt.max(0)
        )));
        self.hurt_creature(foe, hits, events);
        slot.creature(self, events);
    }

    /// A hunting creature may go for a hand: the one in its way, or the
    /// one with the light if light is what it goes to.
    pub(crate) fn goes_for_hand(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.hire.hands.is_empty() || self.actor(id).grabbing {
            return None;
        }
        let stats = self.actor(id).kind.stats()?;
        let here = self.actor(id).pos;
        let out: Vec<(usize, GridPos)> = self
            .hands_out()
            .into_iter()
            .filter_map(|h| Some((h, self.hand_pos(h)?)))
            .filter(|(h, p)| p.level == here.level && !self.groom_spares(id, *h))
            .collect();
        // What goes to the light goes to whoever carries it.
        if stats.traits.drawn_to_light && self.carried_light().is_none() {
            let bearer = out
                .iter()
                .filter(|(h, p)| {
                    self.hire.hands[*h].trade == Trade::Torchbearer
                        && p.distance(here) <= stats.sight_of_light as u32
                })
                .min_by_key(|(_, p)| p.distance(here))
                .copied();
            if let Some((h, at)) = bearer {
                if here.is_adjacent(at) {
                    self.creature_strikes_hand(id, h, events);
                    return Some(cost::STEP);
                }
                return Some(self.step_toward(id, at, events).unwrap_or(cost::WAIT));
            }
        }
        // One who fights draws the blow before one who does not.
        let beside = out
            .iter()
            .filter(|(_, p)| p.is_adjacent(here))
            .max_by_key(|(h, _)| self.hire.hands[*h].trade.def().fights)
            .copied();
        let (h, _) = beside?;
        let on_looter = here.is_adjacent(self.player().pos);
        if on_looter && self.play_rng.below_incl(2) != 0 {
            return None;
        }
        self.creature_strikes_hand(id, h, events);
        Some(cost::STEP)
    }

    pub(crate) fn creature_strikes_hand(&mut self, id: ActorId, h: usize, events: &mut Vec<Event>) {
        let Some(target) = self.hire.hands[h].actor else {
            return;
        };
        let (Some(me), Some(them)) = (self.combat_stats(id), self.combat_stats(target)) else {
            return;
        };
        let name = self.hire.hands[h].name.clone();
        let at = self.actor(id).pos;
        let seen = self.is_visible(self.actor(target).pos);
        let who = if self.is_visible(at) {
            format!("The {}", self.actor(id).kind.name())
        } else {
            "Something in the dark".to_string()
        };
        self.fight_on = true;
        self.make_noise(at, loud::FIGHT, Sound::Swing, id, false, events);
        let roll = combat::roll_attack(
            &mut self.play_rng,
            format!("{who} strikes at {name}"),
            vec![Modifier::new("Attack", me.attack)],
            them.defence,
        );
        let (hit, degrees) = (roll.hit, roll.degrees as i32);
        let slot = seen.then(|| self.record_attack(id, target, crate::Blow::Strike, &roll, events));
        if !hit {
            return;
        }
        let armour = if me.traits.ignores_armour {
            0
        } else {
            them.armour
        };
        let dealt = me.damage + 2 * degrees - armour;
        let hits = match wound::classify(dealt, them.threshold) {
            Hurt::None => 0,
            Hurt::Graze(_) | Hurt::Light => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => them.hits,
        };
        if hits == 0 {
            return;
        }
        self.hand_takes(h, hits, seen, events);
        if let Some(slot) = slot {
            slot.creature(self, events);
        }
    }

    /// Hits on a hired hand: it falls at its last, and says so short
    /// of it where the looter can see.
    pub(crate) fn hand_takes(&mut self, h: usize, hits: u32, seen: bool, events: &mut Vec<Event>) {
        let Some(target) = self.hire.hands[h].actor else {
            return;
        };
        let Some(them) = self.actor(target).kind.stats() else {
            return;
        };
        let name = self.hire.hands[h].name.clone();
        let actor = &mut self.actors[target.0 as usize];
        actor.hits_taken += hits;
        if actor.hits_taken >= them.hits {
            self.hand_dies(h, events);
        } else if seen {
            let own = self.field_words(h);
            let line = pick(&mut self.play_rng, &own.hurt);
            events.push(Event::Message(format!("{name} is hurt. \"{line}\"")));
        }
    }

    /// The hands caught by a trap the looter set off: those standing on
    /// it or, for what strikes from the wall or floor, beside it. Each
    /// gets clear on a 4 or more on a d6; the rest take its damage.
    pub(crate) fn hands_in_the_trap(
        &mut self,
        at: GridPos,
        damage: i32,
        beside: bool,
        events: &mut Vec<Event>,
    ) {
        for h in self.hands_out() {
            let Some(id) = self.hire.hands[h].actor else {
                continue;
            };
            let pos = self.actor(id).pos;
            let caught = pos == at || (beside && pos.level == at.level && pos.is_adjacent(at));
            if !caught || !self.actor(id).alive {
                continue;
            }
            let name = self.hire.hands[h].name.clone();
            let seen = self.is_visible(pos);
            let t = &text().hired;
            if self.play_rng.range(1, 6) >= TRAP_DODGE {
                if seen {
                    let line = pick(&mut self.play_rng, &t.ducks);
                    events.push(Event::Message(fill(&line, &name)));
                }
                continue;
            }
            let Some(them) = self.actor(id).kind.stats() else {
                continue;
            };
            let hits = match wound::classify(damage - them.armour, them.threshold) {
                Hurt::None => 0,
                Hurt::Graze(_) | Hurt::Light => 1,
                Hurt::Serious => 2,
                Hurt::Mortal => them.hits,
            };
            if seen {
                let line = pick(&mut self.play_rng, &t.trapped);
                events.push(Event::Message(fill(&line, &name)));
            }
            self.hand_takes(h, hits, seen, events);
        }
    }

    /// A hand standing in a cloud of gas, at the start of its turn: a
    /// third of the time choking gas costs a hit, sleeping gas puts it
    /// down for thirty turns, and panic tries its nerve. Some(cost)
    /// when the gas took the turn.
    fn hand_in_gas(&mut self, h: usize, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let here = self.actor(id).pos;
        let now = self.turn();
        let kind = self
            .clouds
            .iter()
            .find(|c| c.until > now && c.pos.level == here.level && c.pos.distance(here) <= 1)
            .map(|c| c.kind)?;
        if self.play_rng.range(1, 3) != 1 {
            return None;
        }
        let name = self.hire.hands[h].name.clone();
        let seen = self.is_visible(here);
        let t = &text().hired;
        match kind {
            crate::trap::TrapKind::ChokingGas => {
                if seen {
                    let line = pick(&mut self.play_rng, &t.chokes);
                    events.push(Event::Message(fill(&line, &name)));
                }
                self.hand_takes(h, 1, seen, events);
                Some(cost::WAIT)
            }
            crate::trap::TrapKind::SleepingGas => {
                if seen {
                    let line = pick(&mut self.play_rng, &t.sleeps);
                    events.push(Event::Message(fill(&line, &name)));
                }
                Some(crate::trap::SLEEP_TURNS as u32 * cost::STEP)
            }
            _ => {
                self.hand_nerve(h, events);
                None
            }
        }
    }

    // ---- after every action ----------------------------------------------

    /// What the looter's last action means to the hands: the way taken
    /// between levels, what has come into sight, a wound, the bleeding
    /// to be stopped, a rite about to be trodden on, a pack carried off.
    pub(crate) fn hire_settle(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if let Some(was) = self.hire.was_at.filter(|w| w.level != here.level) {
            self.hire.came_by.push((was, here));
            if self.hire.came_by.len() > 6 {
                self.hire.came_by.remove(0);
            }
        }
        self.hire.was_at = Some(here);
        let serious = self
            .player()
            .health
            .wounds
            .iter()
            .filter(|w| w.severity == Severity::Serious)
            .count() as u32;
        let worse = serious > self.hire.wounds;
        self.hire.wounds = serious;
        let out = self.hands_out();
        if out.is_empty() || self.over.is_some() {
            return;
        }
        // A serious wound to the one who pays them.
        if worse {
            for h in &out {
                if self.hand_within(*h, EARSHOT) {
                    self.hand_nerve(*h, events);
                }
            }
        }
        // The first sight of something of the third tier or worse.
        let dire = self.actors().any(|(id, a)| {
            id != ActorId::PLAYER
                && a.alive
                && a.revealed
                && self.is_visible(a.pos)
                && a.kind.stats().is_some_and(|s| s.tier >= 3)
                && self.hand_of(id).is_none()
        });
        if dire {
            for h in &out {
                if !self.hire.hands[*h].tested && self.hand_within(*h, EARSHOT) {
                    self.hire.hands[*h].tested = true;
                    self.hand_nerve(*h, events);
                }
            }
        }
        let t = &text().hired;
        // The dying looter's one more chance: a hand's Healing at Severe.
        if self.player().health.is_down() {
            let helper = self
                .hands_out()
                .into_iter()
                .find(|h| !self.hire.hands[*h].tried && self.hand_within(*h, AT_HAND));
            if let Some(h) = helper {
                self.hire.hands[h].tried = true;
                let name = self.hire.hands[h].name.clone();
                let mut character = Character::default();
                character.set_attribute(Attribute::Wits, 2, 100_000);
                character.set_skill(
                    Skill::Healing,
                    self.hire.hands[h].trade.def().healing,
                    100_000,
                );
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Healing,
                    Difficulty::Severe,
                    vec![],
                );
                let saved = result.success;
                events.push(Event::Check(result));
                let lines = if saved { &t.saves } else { &t.fails_to_save };
                let line = pick(&mut self.play_rng, lines);
                events.push(Event::Message(fill(&line, &name)));
                if saved {
                    let health = &mut self.player_mut().health;
                    health.dying = None;
                    health.stabilised = true;
                }
            }
        } else {
            for h in self.hands_out() {
                self.hire.hands[h].tried = false;
            }
        }
        // A lore-reader says so before a rite is disturbed.
        let reader = self
            .hands_out()
            .into_iter()
            .find(|h| self.hire.hands[*h].trade.def().lore > 0 && self.hand_within(*h, AT_HAND));
        if let Some(h) = reader {
            let warded: Vec<usize> = (0..self.traps.len())
                .filter(|i| {
                    let trap = &self.traps[*i];
                    trap.kind == crate::trap::TrapKind::Ward
                        && !trap.found
                        && !trap.disarmed
                        && trap.pos.level == here.level
                        && trap.pos.distance(here) <= 2
                })
                .collect();
            for id in warded {
                let line = pick(&mut self.play_rng, &t.warns);
                events.push(Event::Message(fill(&line, &self.hire.hands[h].name)));
                self.reveal_trap(id, events);
            }
        }
        // One hired under the earth who means to keep what they carry
        // goes when nobody is looking.
        for h in self.hands_out() {
            let hand = &self.hire.hands[h];
            let laden = hand
                .pack
                .is_some_and(|p| !self.container(p).items().is_empty());
            let unseen = self.hand_pos(h).is_some_and(|p| !self.is_visible(p));
            if hand.faithless && laden && unseen {
                let name = hand.name.clone();
                self.lose_pack(h);
                self.hand_leaves(h);
                self.hire.hands[h].lot = Lot::Gone;
                let line = pick(&mut self.play_rng, &t.scavenger_gone);
                events.push(Event::Message(fill(&line, &name)));
            }
        }
    }

    // ---- a scavenger for a porter ----------------------------------------

    /// What a scavenger asks a day to carry, in tenths of silver.
    pub fn scavenger_wage(&self) -> u32 {
        let d = &data().camp.hired;
        (Trade::Porter.def().pay * d.scavenger_pay)
            .div_ceil(100)
            .max(1)
            * 10
    }

    /// Whether a scavenger can still be asked to carry.
    pub(crate) fn scavenger_for_hire(&self, id: ActorId) -> Result<(), String> {
        if self.hire.refused.contains(&id) {
            return Err("They have said no.".into());
        }
        if self.hands_out().len() as u32 >= self.hire_limit() {
            return Err("You could not keep another in hand.".into());
        }
        if self.purse() < self.scavenger_wage() {
            return Err("You do not carry that much.".into());
        }
        Ok(())
    }

    /// Empathy at Hard to hire a caught scavenger as a porter, for half
    /// a porter's pay. One in six runs off with the pack.
    pub(crate) fn hire_scavenger(
        &mut self,
        id: ActorId,
        name: String,
        events: &mut Vec<Event>,
    ) -> bool {
        let t = &text().hired;
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Empathy,
            Difficulty::Hard,
            vec![],
        );
        let agreed = result.success;
        events.push(Event::Check(result));
        if !agreed {
            self.hire.refused.push(id);
            let line = pick(&mut self.play_rng, &t.scavenger_refuses);
            events.push(Event::Message(fill(&line, &name)));
            return false;
        }
        let wage = self.scavenger_wage();
        self.pay(wage, events);
        let d = &data().camp.hired;
        let faithless = self.play_rng.below_incl(d.scavenger_runs - 1) == 0;
        let pack = self.new_container(Some(PACK));
        let day = self.day();
        self.dress_hand(id, name.clone());
        self.hire.hands.push(Hand {
            name: name.clone(),
            trade: Trade::Porter,
            trips: 0,
            lot: Lot::Out,
            actor: Some(id),
            order: Order::Follow,
            post: None,
            job: None,
            pack,
            wage,
            day,
            stray: true,
            tested: false,
            deep: true,
            broke_at: 0,
            faithless,
            tried: false,
        });
        let line = pick(&mut self.play_rng, &t.scavenger_hired);
        events.push(Event::Message(fill(&line, &name)));
        events.push(Event::Paid);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, ItemDest};
    use crate::background::Background;
    use crate::camp::Trader;
    use crate::entity::ItemKind;
    use crate::loot::Find;
    use crate::schedule::TURN;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "##############################",
            "#............................#",
            "#@...........................#",
            "#............................#",
            "##############################",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 5);
        w.no_wandering = true;
        w.player_mut().pos = at(8, 2);
        let purse = w.purse();
        w.earn(5000 - purse.min(5000), &mut Vec::new());
        w.refresh_sight();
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
            .join(" | ")
    }

    fn said(events: &[Event], lines: &[String]) -> bool {
        let all = messages(events);
        lines.iter().any(|l| {
            l.split('{')
                .map(|part| part.split_once('}').map_or(part, |(_, rest)| rest))
                .all(|part| all.contains(part))
        })
    }

    /// The next two dice thrown come up as wanted.
    fn dice(w: &mut World, want: (i32, i32)) {
        let seed = (0..100_000u64)
            .find(|seed| {
                let mut rng = crate::rng::Rng::new(*seed);
                (rng.range(1, 6), rng.range(1, 6)) == want
            })
            .expect("some seed rolls that");
        w.play_rng = crate::rng::Rng::new(seed);
    }

    /// Takes one on, wherever the looter is.
    fn take_on(w: &mut World, trade: Trade) -> (usize, ActorId) {
        assert!(w.hire_hand(trade, &mut Vec::new()));
        let h = w.hire.hands.len() - 1;
        (h, w.hire.hands[h].actor.expect("they stand by the looter"))
    }

    fn wait(w: &mut World, turns: u32) -> Vec<Event> {
        (0..turns).flat_map(|_| w.perform(Action::Wait)).collect()
    }

    fn camp() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(11, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(3000);
        w.no_wandering = true;
        w
    }

    fn at_the_post(w: &mut World) {
        let (_, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Hiring))
            .expect("the post is on the map");
        let post = st.pos;
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| post.offset(dx, dy))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
    }

    fn offer(w: &World, trade: Trade) -> Offer {
        w.offers(Trader::Hiring)
            .into_iter()
            .find(|o| o.deal == Deal::Hire(trade))
            .expect("every trade is on the list")
    }

    #[test]
    fn a_hand_beside_a_blade_trap_ducks_or_is_cut() {
        let (mut cut, mut ducked) = (0, 0);
        for seed in 0..40 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            let (_, id) = take_on(&mut w, Trade::ManAtArms);
            let here = w.player().pos;
            let trap = w.add_trap(crate::trap::TrapKind::Blade, here.offset(1, 0), 1);
            w.actors[id.0 as usize].pos = here.offset(1, 1);
            w.spring(trap, here, false, &mut Vec::new());
            match w.actor(id).hits_taken {
                0 => ducked += 1,
                _ => cut += 1,
            }
        }
        assert!(cut > 0 && ducked > 0, "{cut} cut, {ducked} ducked");
        // Two away, the blade misses them.
        let mut w = hall();
        let (_, id) = take_on(&mut w, Trade::ManAtArms);
        let here = w.player().pos;
        let trap = w.add_trap(crate::trap::TrapKind::Blade, here.offset(1, 0), 1);
        w.actors[id.0 as usize].pos = here.offset(3, 1);
        for _ in 0..10 {
            w.spring(trap, here, false, &mut Vec::new());
        }
        assert_eq!(w.actor(id).hits_taken, 0);
    }

    #[test]
    fn a_hand_left_waiting_in_choking_gas_chokes() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Torchbearer);
        let here = w.player().pos;
        let spot = here.offset(8, 0);
        w.actors[id.0 as usize].pos = spot;
        w.hire.hands[h].order = Order::Wait;
        w.hire.hands[h].post = Some(spot);
        let until = w.turn() + crate::trap::CLOUD_TURNS;
        w.clouds.push(crate::trap::Cloud {
            kind: crate::trap::TrapKind::ChokingGas,
            pos: spot,
            until,
            spent: false,
        });
        w.refresh_sight();
        let events = wait(&mut w, crate::trap::CLOUD_TURNS as u32);
        assert!(w.actor(id).hits_taken > 0, "{}", messages(&events));
        assert!(said(&events, &text().hired.chokes), "{}", messages(&events));
        // The looter, well clear of it, breathes easy.
        assert_eq!(w.player().health.penalty(), 0);
    }

    #[test]
    fn the_five_trades_are_as_the_table_gives_them() {
        let row = |t: Trade| {
            let d = t.def();
            (
                d.pay,
                d.carries,
                d.stats.morale.unwrap(),
                d.stats.hits,
                d.stats.defence,
            )
        };
        assert_eq!(row(Trade::Torchbearer), (5, 10, 5, 1, 8));
        assert_eq!(row(Trade::Porter), (8, 30, 6, 2, 8));
        assert_eq!(row(Trade::Digger), (12, 0, 6, 2, 9));
        assert_eq!(row(Trade::LoreReader), (20, 0, 5, 1, 8));
        assert_eq!(row(Trade::ManAtArms), (25, 0, 8, 3, 12));
        let arms = Trade::ManAtArms.def();
        assert_eq!(
            (
                arms.stats.attack,
                arms.stats.damage,
                arms.stats.armour,
                arms.stats.threshold
            ),
            (6, 5, 1, 7)
        );
        assert_eq!(arms.share, 10);
        assert_eq!(
            (Trade::Digger.def().toil, Trade::Digger.def().stats.attack),
            (3, 3)
        );
        assert_eq!(Trade::LoreReader.def().lore, 4);
        for t in Trade::ALL {
            assert_eq!(t.kind().trade(), Some(t));
            assert_eq!(t.kind().name(), t.name());
            assert_eq!(t.kind().stats(), Some(t.def().stats));
        }
    }

    #[test]
    fn half_the_looters_empathy_hire_on_for_pay_in_advance() {
        let mut w = camp();
        at_the_post(&mut w);
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 1, 100_000);
        assert_eq!(w.hire_limit(), 1);
        let row = offer(&w, Trade::Porter);
        assert!(row.live, "{}", row.note);
        assert_eq!(row.price, Some(80));
        // Men-at-arms wait for the palisade.
        let arms = offer(&w, Trade::ManAtArms);
        assert!(!arms.live);
        assert_eq!(arms.note, text().hired.refuse_stage[0]);

        let funds = w.funds();
        let events = w.perform(Action::Deal(Deal::Hire(Trade::Porter)));
        assert!(said(&events, &text().hired.hired), "{}", messages(&events));
        assert_eq!(w.funds(), funds - 80);
        let out = w.hands_out();
        assert_eq!(out.len(), 1);
        let hand = &w.hire().hands[out[0]];
        assert!(!hand.name.is_empty());
        assert!(hand.pack.is_some());
        let id = hand.actor.unwrap();
        assert!(w.actor(id).pos.distance(w.player().pos) <= 4);
        assert_eq!(w.actor(id).kind, ActorKind::Porter);
        // One is all a looter with no way with people can keep.
        let row = offer(&w, Trade::Torchbearer);
        assert!(!row.live);
        assert!(row.note.contains('1'), "{}", row.note);
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 5, 100_000);
        assert_eq!(w.hire_limit(), 3);
        assert!(offer(&w, Trade::Torchbearer).live);
    }

    #[test]
    fn hands_walk_the_trail_out_and_home_and_set_down_what_they_carry() {
        let mut w = camp();
        at_the_post(&mut w);
        w.perform(Action::Deal(Deal::Hire(Trade::Porter)));
        let h = w.hands_out()[0];
        let id = w.hire().hands[h].actor.unwrap();
        let pack = w.hire().hands[h].pack.unwrap();
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(!w.at_camp());
        let here = w.player().pos;
        assert_eq!(w.actor(id).pos.level, here.level);
        assert!(w.actor(id).pos.distance(here) <= 5);
        // Something for the pack.
        let cup = w
            .hand(Find::plain(ItemKind::Torch), &mut Vec::new())
            .unwrap();
        w.detach(cup);
        w.reattach(cup, ItemLocation::Container(pack), None);
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(w.at_camp());
        assert!(
            said(&events, &text().hired.comes_home),
            "{}",
            messages(&events)
        );
        assert_eq!(w.item(cup).location, ItemLocation::Ground(w.player().pos));
        assert!(!w.actor(id).alive, "paid off and gone to a fire");
        assert_eq!(w.hire().hands[h].lot, Lot::Roll);
        assert_eq!(w.hire().hands[h].trips, 1);
        assert_eq!(w.hire().owed, 0, "out and back in the day");
        // The same porter is there to be hired again, by name.
        at_the_post(&mut w);
        let name = w.hire().hands[h].name.clone();
        assert!(offer(&w, Trade::Porter).label.contains(&name));
    }

    #[test]
    fn a_night_out_is_double_pay_and_a_debt_left_shuts_the_post() {
        let mut w = camp();
        at_the_post(&mut w);
        w.perform(Action::Deal(Deal::Hire(Trade::Torchbearer)));
        let mut events = Vec::new();
        w.travel(&mut events);
        // Kept out past the next dawn.
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        w.skip(day, &mut events);
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(
            said(&events, &text().hired.overnight),
            "{}",
            messages(&events)
        );
        assert_eq!(
            w.hire().owed,
            100,
            "five silver, doubled, for the second day"
        );
        at_the_post(&mut w);
        let row = offer(&w, Trade::Porter);
        assert!(!row.live);
        assert_eq!(row.note, text().hired.refuse_debt[0]);
        // Paid, the post deals again.
        let funds = w.funds();
        let events = w.perform(Action::Deal(Deal::Settle));
        assert!(
            said(&events, &text().hired.settled),
            "{}",
            messages(&events)
        );
        assert_eq!((w.hire().owed, w.funds()), (0, funds - 100));
        assert!(offer(&w, Trade::Porter).live);

        // Left unpaid, nobody hires on for three visits.
        w.hire.owed = 500;
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(said(&events, &text().hired.unpaid), "{}", messages(&events));
        assert_eq!(w.hire().shunned, 3);
        w.travel(&mut events);
        w.hire.owed = 0;
        at_the_post(&mut w);
        let row = offer(&w, Trade::Porter);
        assert!(!row.live);
        assert_eq!(row.note, text().hired.refuse_shunned[0]);
        for _ in 0..2 {
            w.travel(&mut events);
            w.travel(&mut events);
        }
        assert_eq!(w.hire().shunned, 0);
        at_the_post(&mut w);
        assert!(offer(&w, Trade::Porter).live);
    }

    #[test]
    fn three_expeditions_prove_a_hand() {
        let mut w = camp();
        let mut events = Vec::new();
        for trip in 1..=3 {
            at_the_post(&mut w);
            w.perform(Action::Deal(Deal::Hire(Trade::Digger)));
            w.travel(&mut events);
            events.clear();
            w.travel(&mut events);
            assert_eq!(w.hire().hands[0].trips, trip);
        }
        assert!(said(&events, &text().hired.proven), "{}", messages(&events));
        assert_eq!(w.hire().hands.len(), 1, "the same digger each time");
        at_the_post(&mut w);
        let row = offer(&w, Trade::Digger);
        assert_eq!(row.price, Some(110), "a silver less a day");
        assert!(row.label.contains("proven"));
        // And a steadier nerve: a seven holds where the morale is six.
        w.perform(Action::Deal(Deal::Hire(Trade::Digger)));
        dice(&mut w, (4, 3));
        assert!(w.hand_nerve(0, &mut events));
        let (other, _) = {
            w.player_mut()
                .character
                .set_skill(Skill::Empathy, 6, 100_000);
            w.hire.hands[0].lot = Lot::Roll;
            w.hire.hands[0].trips = 0;
            take_on(&mut w, Trade::Digger)
        };
        dice(&mut w, (4, 3));
        assert!(!w.hand_nerve(other, &mut events));
        // A feast and a name in the camp take a silver off each.
        w.camp.feast = true;
        w.camp.legend = true;
        assert_eq!(w.wage(Trade::Porter), 60);
    }

    #[test]
    fn orders_are_talk_and_a_hand_does_as_told() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::ManAtArms);
        // Following keeps them within two tiles.
        for _ in 0..8 {
            w.perform(Action::Move(Dir8::E));
        }
        assert!(w.actor(id).pos.distance(w.player().pos) <= 2);
        // An order is two turns.
        let time = w.time();
        let events = w.perform(Action::Order(h as u8, Order::Wait));
        assert!(said(&events, &text().hired.wait), "{}", messages(&events));
        assert_eq!(w.time(), time + 2 * TURN);
        let stayed = w.actor(id).pos;
        for _ in 0..6 {
            w.perform(Action::Move(Dir8::E));
        }
        assert_eq!(w.actor(id).pos, stayed);
        // The same order again is not one.
        let time = w.time();
        w.perform(Action::Order(h as u8, Order::Wait));
        assert_eq!(w.time(), time);
        // Hold: they come and take the tile the looter stood on.
        let spot = w.player().pos;
        let events = w.perform(Action::Order(h as u8, Order::Hold));
        assert!(said(&events, &text().hired.hold), "{}", messages(&events));
        for _ in 0..3 {
            w.perform(Action::Move(Dir8::E));
        }
        wait(&mut w, 8);
        assert_eq!(w.actor(id).pos, spot);
        // Out of earshot there is nobody to tell.
        w.player_mut().pos = at(2, 2);
        assert!(w.order_rows().is_empty());
        // Sent home, they are gone from the map and wait at the camp.
        w.player_mut().pos = spot.offset(1, 0);
        w.perform(Action::Order(h as u8, Order::GoHome));
        wait(&mut w, 2);
        assert!(!w.actor(id).alive);
        assert_eq!(w.hire().hands[h].lot, Lot::Home);
        // Only those who fight hold, only diggers dig, only packs carry.
        let (p, _) = take_on(&mut w, Trade::Porter);
        let orders: Vec<Order> = w
            .order_rows()
            .into_iter()
            .filter(|r| r.hand == p as u8)
            .map(|r| r.order)
            .collect();
        assert_eq!(
            orders,
            [Order::Follow, Order::Wait, Order::Carry, Order::GoHome]
        );
    }

    #[test]
    fn walking_into_a_hand_changes_places() {
        let mut w = hall();
        let (_, id) = take_on(&mut w, Trade::Porter);
        let here = w.player().pos;
        w.actors[id.0 as usize].pos = here.offset(1, 0);
        let events = w.perform(Action::Move(Dir8::E));
        assert!(said(&events, &text().hired.swap), "{}", messages(&events));
        assert_eq!(w.player().pos, here.offset(1, 0));
        assert_eq!(w.actor(id).pos, here);
        assert_eq!(w.actor(id).hits_taken, 0, "and is not a blow");
        // Nor is a blow aimed at them one.
        let time = w.time();
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Actor(id),
            crate::world::Interaction::Attack(crate::fight::Blow::Strike),
        ));
        assert_eq!((w.time(), w.actor(id).hits_taken), (time, 0));
    }

    #[test]
    fn a_torchbearer_lights_the_way_two_tiles_behind() {
        let mut w = hall();
        assert!(w.carried_light().is_none());
        assert_eq!(w.sight().brightness(w.player().pos), 0);
        let (_, id) = take_on(&mut w, Trade::Torchbearer);
        w.refresh_sight();
        assert!(w.sight().brightness(w.player().pos) > 0);
        assert_eq!(w.hired_lights(), [w.actor(id).pos]);
        for _ in 0..10 {
            w.perform(Action::Move(Dir8::E));
        }
        let far = w.actor(id).pos.distance(w.player().pos);
        assert_eq!(far, 2, "behind, not on the looter's heels");
        assert!(w.sight().brightness(w.player().pos) > 0);
    }

    #[test]
    fn a_porter_follows_at_the_elbow_so_the_pack_is_in_reach() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Porter);
        let here = w.player().pos;
        w.actors[id.0 as usize].pos = here.offset(4, 0);
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(id).pos.distance(here), 1);
        let row = w
            .order_rows()
            .into_iter()
            .find(|r| r.hand == h as u8 && r.order == Order::Carry)
            .expect("a porter carries");
        assert!(row.live, "{}", row.note);
    }

    #[test]
    fn a_pack_is_reached_from_beside_and_takes_what_was_agreed() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Torchbearer);
        let pack = w.hire().hands[h].pack.unwrap();
        let here = w.player().pos;
        w.actors[id.0 as usize].pos = here.offset(1, 0);
        w.perform(Action::Order(h as u8, Order::Wait));
        let events = w.perform(Action::Order(h as u8, Order::Carry));
        assert!(events.contains(&Event::ContainerOpened(pack)));
        assert!(w.storage_in_reach(pack));
        // Ten stones is what a torchbearer carries: what comes to that goes in, and
        // one more does not.
        let weight = ItemKind::Pickaxe.weight();
        let fits = (100 / weight) as usize;
        let picks: Vec<_> = (0..fits + 1)
            .map(|_| {
                w.spawn_item(ItemKind::Pickaxe, ItemLocation::Ground(here))
                    .expect("there is room on the floor")
            })
            .collect();
        for pick in &picks[..fits] {
            w.perform(Action::MoveItem(*pick, ItemDest::Container(pack, None)));
            assert_eq!(w.item(*pick).location, ItemLocation::Container(pack));
        }
        let events = w.perform(Action::MoveItem(
            picks[fits],
            ItemDest::Container(pack, None),
        ));
        assert!(said(&events, &text().hired.full), "{}", messages(&events));
        assert_ne!(w.item(picks[fits]).location, ItemLocation::Container(pack));
        // From across the room it cannot be got at.
        w.player_mut().pos = here.offset(-4, 0);
        assert!(!w.storage_in_reach(pack));
        let row = w
            .order_rows()
            .into_iter()
            .find(|r| r.order == Order::Carry)
            .unwrap();
        assert!(!row.live);
    }

    /// The world as it would be with dice that make `f` come true.
    fn with_luck(w: &World, f: impl Fn(&mut World) -> bool) -> World {
        (0..2000u64)
            .find_map(|seed| {
                let mut c = w.clone();
                c.play_rng = crate::rng::Rng::new(seed);
                f(&mut c).then_some(c)
            })
            .expect("some dice do it")
    }

    fn hunt(w: &mut World, id: ActorId) {
        let (now, at) = (w.time, w.player().pos);
        let actor = &mut w.actors[id.0 as usize];
        actor.mind.state = State::Hunting;
        actor.mind.seen_at = now;
        actor.mind.last_known = Some(at);
        actor.revealed = true;
        actor.met = true;
    }

    #[test]
    fn a_digger_left_to_it_clears_the_way_alone() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Digger);
        // Nothing to dig, nothing to tell them.
        let row = |w: &World| {
            w.order_rows()
                .into_iter()
                .find(|r| r.order == Order::Dig)
                .unwrap()
        };
        assert!(!row(&w).live);
        let rubble = w.spawn_structure(StructureKind::Rubble, at(12, 2));
        w.structures[rubble.0 as usize].base_turns = 12;
        assert!(row(&w).live);
        let events = w.perform(Action::Order(h as u8, Order::Dig));
        assert!(said(&events, &text().hired.dig), "{}", messages(&events));
        // The looter does nothing, and it is done in the plain time.
        let events = wait(&mut w, 20);
        assert!(said(&events, &text().hired.dug), "{}", messages(&events));
        assert_eq!(w.structure(rubble).state, OpenState::Open);
        assert_eq!(w.hire().hands[h].order, Order::Follow);
        let _ = id;
    }

    #[test]
    fn a_digger_beside_the_looter_makes_it_two_thirds_of_the_work() {
        let turns = |with: bool| {
            let mut w = hall();
            let shovel = w.hand(Find::plain(ItemKind::Shovel), &mut Vec::new());
            assert!(shovel.is_some());
            if with {
                take_on(&mut w, Trade::Digger);
                assert!(w
                    .task_modifiers(Job::ClearRubble)
                    .iter()
                    .any(|m| m.value == 1 && m.label.contains("lends a hand")));
            }
            let rubble = w.spawn_structure(StructureKind::Rubble, at(9, 2));
            w.structures[rubble.0 as usize].base_turns = 30;
            w.perform(Action::Move(Dir8::E));
            let total = w.structure(rubble).work_total;
            let mut spent = 1;
            while w.structure(rubble).state == OpenState::Closed && spent < 500 {
                w.player_mut().stamina = 20;
                w.perform(Action::Continue);
                spent += 1;
            }
            (total, spent)
        };
        let (total, alone) = turns(false);
        assert_eq!(alone, total);
        let (total, helped) = turns(true);
        let two_thirds = (total * 2).div_ceil(3);
        assert!(helped.abs_diff(two_thirds) <= 1, "{helped} of {total}");
    }

    #[test]
    fn a_man_at_arms_meets_what_comes_and_takes_the_blow_meant_for_the_looter() {
        let mut w = hall();
        // A light, to see it by.
        take_on(&mut w, Trade::Torchbearer);
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 4, 100_000);
        let (h, id) = take_on(&mut w, Trade::ManAtArms);
        let name = w.hire().hands[h].name.clone();
        let here = w.player().pos;
        w.actors[id.0 as usize].pos = here.offset(2, 0);
        let foe = w.spawn_actor(ActorKind::Ghoul, here.offset(8, 0)).unwrap();
        hunt(&mut w, foe);
        let mut theirs = 0;
        let mut mine = 0;
        for _ in 0..60 {
            for e in w.perform(Action::Wait) {
                if let Event::Attack(roll) = e {
                    theirs += roll.label.starts_with(&format!("{name} strikes")) as u32;
                    mine += roll.label.ends_with(&format!("strikes at {name}")) as u32;
                }
            }
            if !w.actor(foe).alive || w.hire().hands[h].lot != Lot::Out {
                break;
            }
        }
        assert!(theirs > 0, "the man-at-arms fights");
        assert!(mine > 0, "and is fought");
        assert_eq!(
            w.player().health.wound_points(),
            0,
            "the looter behind them is not touched"
        );
        // A porter does not fight, but stands in the way all the same.
        let mut w = hall();
        take_on(&mut w, Trade::Torchbearer);
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 4, 100_000);
        let (p, porter) = take_on(&mut w, Trade::Porter);
        let name = w.hire().hands[p].name.clone();
        w.actors[porter.0 as usize].pos = here.offset(2, 0);
        w.perform(Action::Order(p as u8, Order::Wait));
        let foe = w.spawn_actor(ActorKind::Ghoul, here.offset(3, 0)).unwrap();
        hunt(&mut w, foe);
        let events = wait(&mut w, 30);
        assert!(events.iter().any(
            |e| matches!(e, Event::Attack(r) if r.label.ends_with(&format!("strikes at {name}")))
        ));
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::Attack(r) if r.label.starts_with(&name))));
    }

    #[test]
    fn what_goes_to_the_light_goes_to_the_one_carrying_it() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Torchbearer);
        let here = w.player().pos;
        w.actors[id.0 as usize].pos = here.offset(-3, 0);
        w.perform(Action::Order(h as u8, Order::Wait));
        // A beetle comes from the looter's side, and goes past.
        let beetle = w
            .spawn_actor(ActorKind::GraveBeetle, here.offset(6, 1))
            .unwrap();
        hunt(&mut w, beetle);
        for _ in 0..40 {
            w.perform(Action::Wait);
            if w.hire().hands[h].lot != Lot::Out {
                break;
            }
        }
        let bearer = w.hire().hands[h].actor.map(|a| w.actor(a).pos);
        assert!(
            bearer.is_none_or(|p| w.actor(beetle).pos.is_adjacent(p)),
            "the beetle is on the torchbearer, or has done for them"
        );
        assert_eq!(w.player().health.wound_points(), 0);
    }

    #[test]
    fn a_dead_hand_leaves_a_body_a_debt_and_dread() {
        let mut w = hall();
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 4, 100_000);
        let (t, bearer) = take_on(&mut w, Trade::Torchbearer);
        let (p, _) = take_on(&mut w, Trade::Porter);
        let pack = w.hire().hands[t].pack.unwrap();
        let torch = w
            .hand(Find::plain(ItemKind::Torch), &mut Vec::new())
            .unwrap();
        w.detach(torch);
        w.reattach(torch, ItemLocation::Container(pack), None);
        w.refresh_sight();
        let fell = w.actor(bearer).pos;
        let dread = w.player().dread;
        // The porter's nerve does not hold.
        let w = with_luck(&w, |w| {
            w.hand_dies(t, &mut Vec::new());
            w.hire().hands[p].lot == Lot::Broken
        });
        assert_eq!(w.hire().hands[t].lot, Lot::Dead);
        assert!(!w.actor(bearer).alive);
        assert_eq!(
            w.hire().owed,
            500,
            "ten days of a torchbearer's pay to the kin"
        );
        assert_eq!(w.player().dread, dread + DEATH_DREAD);
        assert_eq!(w.item(torch).location, ItemLocation::Ground(fell));
        assert!(w
            .structures()
            .any(|(_, s)| s.kind == StructureKind::DeadLooter && s.pos == fell));
        assert!(w.hired_lights().is_empty(), "and the light is out");
    }

    #[test]
    fn the_sight_of_something_dire_tries_each_hand_once() {
        let mut w = hall();
        let (h, id) = take_on(&mut w, Trade::Torchbearer);
        let here = w.player().pos;
        let wight = w.spawn_actor(ActorKind::Wight, here.offset(4, 0)).unwrap();
        w.actors[wight.0 as usize].revealed = true;
        w.actors[wight.0 as usize].met = true;
        // Good dice: they hold, and are not asked again.
        let mut held = with_luck(&w, |w| {
            let events = w.perform(Action::Wait);
            messages(&events).contains("holds (morale")
        });
        assert_eq!(held.hire().hands[h].lot, Lot::Out);
        let events = wait(&mut held, 5);
        assert!(!messages(&events).contains("morale"));
        // By the hearth ring there is nothing to hold against.
        let mut warm = w.clone();
        let ring = crate::entity::ItemLocation::Equipped(crate::EquipSlot::Trinket);
        warm.spawn_item(crate::ItemKind::HearthRing, ring);
        for _ in 0..40 {
            assert!(warm.hand_nerve(h, &mut Vec::new()));
        }
        // Bad dice: they run, and are soon gone, to the camp or for good.
        let mut ran = with_luck(&w, |w| {
            let events = w.perform(Action::Wait);
            messages(&events).contains("breaks and runs (morale")
        });
        assert_eq!(ran.hire().hands[h].lot, Lot::Broken);
        assert!(
            ran.order_rows().is_empty(),
            "nobody orders one who is running"
        );
        let was = ran.actor(id).pos.distance(ran.actor(wight).pos);
        wait(&mut ran, 3);
        assert!(ran.actor(id).pos.distance(ran.actor(wight).pos) > was);
        wait(&mut ran, RUNS_FOR as u32 + 2);
        assert!(!ran.actor(id).alive);
        assert!(matches!(ran.hire().hands[h].lot, Lot::Lost | Lot::Fled));
        // One in three is never seen at the camp again, with the pack.
        for lot in [Lot::Lost, Lot::Fled] {
            let mut w = ran.clone();
            let pack = w.hire().hands[h].pack.unwrap();
            let torch = w
                .hand(Find::plain(ItemKind::Torch), &mut Vec::new())
                .unwrap();
            w.detach(torch);
            w.reattach(torch, ItemLocation::Container(pack), None);
            w.hire.hands[h].lot = lot;
            let mut events = Vec::new();
            w.hired_travel(true, &w.company_voices(), &mut events);
            if lot == Lot::Lost {
                assert!(said(&events, &text().hired.never_seen));
                assert_eq!(w.item(torch).location, ItemLocation::Gone);
                assert_eq!(w.hire().hands[h].lot, Lot::Gone);
            } else {
                assert!(said(&events, &text().hired.came_back));
                assert_eq!(w.item(torch).location, ItemLocation::Ground(w.player().pos));
                assert_eq!(w.hire().hands[h].lot, Lot::Roll);
                assert_eq!(w.hire().hands[h].trips, 0, "running is not an expedition");
            }
        }
    }

    #[test]
    fn a_serious_wound_to_the_looter_tries_their_nerve() {
        let mut w = hall();
        take_on(&mut w, Trade::Porter);
        let mut events = Vec::new();
        w.add_wound(crate::wound::Location::Body, Severity::Light, &mut events);
        let events = w.perform(Action::Wait);
        assert!(!messages(&events).contains("morale"));
        let mut events = Vec::new();
        w.add_wound(crate::wound::Location::Body, Severity::Serious, &mut events);
        let events = w.perform(Action::Wait);
        assert!(
            messages(&events).contains("morale"),
            "{}",
            messages(&events)
        );
        // Once for each wound.
        let events = w.perform(Action::Wait);
        assert!(!messages(&events).contains("morale"));
    }

    #[test]
    fn a_hand_may_stop_the_bleeding_of_a_dying_looter_once() {
        let mut w = hall();
        let (h, _) = take_on(&mut w, Trade::LoreReader);
        let mut events = Vec::new();
        for _ in 0..3 {
            w.add_wound(crate::wound::Location::Body, Severity::Serious, &mut events);
        }
        assert!(w.player().health.is_down());
        w.hire.wounds = 3;
        let saved = with_luck(&w, |w| {
            let events = w.perform(Action::Wait);
            said(&events, &text().hired.saves)
        });
        assert!(!saved.player().health.is_down());
        assert!(saved.player().health.stabilised);
        let mut lost = with_luck(&w, |w| {
            let events = w.perform(Action::Wait);
            said(&events, &text().hired.fails_to_save)
        });
        assert!(lost.player().health.is_down());
        assert!(lost.hire().hands[h].tried);
        let events = lost.perform(Action::Wait);
        assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
    }

    #[test]
    fn a_lore_reader_reads_warns_and_will_not_go_below_the_crypts() {
        let mut w = hall();
        assert!(w.lore_modifier().is_none());
        let own = w.player().character.skill(Skill::Lore) as i32;
        let (h, id) = take_on(&mut w, Trade::LoreReader);
        let m = w.lore_modifier().expect("their Lore is the better");
        assert_eq!(m.value, 4 - own);
        assert!(m.label.contains("reads it for you"));
        // A looter who reads as well needs no reader.
        w.player_mut().character.set_skill(Skill::Lore, 4, 100_000);
        assert!(w.lore_modifier().is_none());
        // A rite laid two tiles off is pointed out before it is trodden on.
        let here = w.player().pos;
        let ward = w.add_trap(crate::trap::TrapKind::Ward, here.offset(2, 1), 2);
        let events = w.perform(Action::Wait);
        assert!(said(&events, &text().hired.warns), "{}", messages(&events));
        assert!(w.traps[ward].found);
        // The way down past the crypts is where they stop.
        let from = w.actor(id).pos;
        w.hire
            .came_by
            .push((from, GridPos::new(crate::maze::MAZE, 5, 5)));
        w.actors[0].pos = GridPos::new(crate::maze::MAZE, 5, 5);
        let mut events = Vec::new();
        w.hand_acts(h, id, &mut events);
        assert!(said(&events, &text().hired.below), "{}", messages(&events));
        assert_eq!(w.hire().hands[h].order, Order::Wait);
        assert_eq!(w.actor(id).pos, from);
    }

    #[test]
    fn a_man_at_arms_comes_with_the_palisade_and_takes_a_tenth() {
        let mut w = camp();
        w.camp.fenced = 2000;
        assert_eq!(w.camp_stage(), Stage::Palisade);
        at_the_post(&mut w);
        let row = offer(&w, Trade::ManAtArms);
        assert!(row.live, "{}", row.note);
        assert_eq!(row.price, Some(250));
        w.perform(Action::Deal(Deal::Hire(Trade::ManAtArms)));
        let mut events = Vec::new();
        w.travel(&mut events);
        w.travel(&mut events);
        let funds = w.funds();
        let mut events = Vec::new();
        w.earn_sale(1000, None, &mut events);
        assert!(said(&events, &text().hired.share), "{}", messages(&events));
        assert_eq!(w.funds(), funds + 1000 - 100);
        // The next time out it is a new bargain.
        w.travel(&mut events);
        let funds = w.funds();
        w.earn_sale(1000, None, &mut events);
        assert_eq!(w.funds(), funds + 1000);
    }

    #[test]
    fn a_caught_scavenger_may_carry_for_half_pay_and_may_run_off_with_it() {
        use crate::faction::Approach;
        let field = || {
            let mut w = crate::field::roll_field_for_test(7);
            w.no_wandering = true;
            let here = w.player().pos;
            let purse = w.purse();
            w.earn(1000 - purse.min(1000), &mut Vec::new());
            let spot = crate::field::free_beside(&w, here).expect("room beside the looter");
            let g = w.spawn_scavenger(spot).unwrap();
            w.refresh_sight();
            w.scavenger_yields(g, &mut Vec::new());
            (w, g)
        };
        let sure = |w: &mut World, good: bool| {
            let c = &mut w.player_mut().character;
            c.set_attribute(
                Skill::Empathy.attribute(),
                if good { 5 } else { 1 },
                100_000,
            );
            c.set_skill(Skill::Empathy, if good { 6 } else { 0 }, 100_000);
            dice(w, if good { (6, 6) } else { (2, 1) });
        };
        assert_eq!(World::empty(1).scavenger_wage(), 40);

        // Refused, they are not asked twice.
        let (mut w, g) = field();
        sure(&mut w, false);
        let events = w.perform(Action::Parley(Approach::Hire));
        assert!(
            said(&events, &text().hired.scavenger_refuses),
            "{}",
            messages(&events)
        );
        assert!(w.hands_out().is_empty());
        let row = w
            .parley_offers()
            .into_iter()
            .find(|o| o.approach == Approach::Hire)
            .unwrap();
        assert!(!row.live);

        let (mut w, g2) = field();
        assert_eq!(g, g2);
        let thief = w.gangs()[g].leader;
        let purse = w.purse();
        sure(&mut w, true);
        let events = w.perform(Action::Parley(Approach::Hire));
        assert!(
            said(&events, &text().hired.scavenger_hired),
            "{}",
            messages(&events)
        );
        assert_eq!(w.purse(), purse - 40);
        let h = w.hands_out()[0];
        let hand = w.hire().hands[h].clone();
        assert_eq!(
            (hand.trade, hand.stray, hand.actor),
            (Trade::Porter, true, Some(thief))
        );
        assert!(w.parley().is_none());
        // They follow, and no longer prowl.
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert!(w.actor(thief).pos.distance(w.player().pos) <= 2);
        assert_eq!(w.player().health.wound_points(), 0);
        // One who means to keep the pack goes when nobody is looking.
        let pack = hand.pack.unwrap();
        let torch = w
            .hand(Find::plain(ItemKind::Torch), &mut Vec::new())
            .unwrap();
        w.detach(torch);
        w.reattach(torch, ItemLocation::Container(pack), None);
        let mut honest = w.clone();
        honest.hire.hands[h].faithless = false;
        honest.perform(Action::Order(h as u8, Order::Wait));
        let far = honest.player().pos.offset(40, 0);
        honest.actors[thief.0 as usize].pos = far;
        honest.perform(Action::Wait);
        assert_eq!(honest.hire().hands[h].lot, Lot::Out);
        w.hire.hands[h].faithless = true;
        w.perform(Action::Order(h as u8, Order::Wait));
        w.actors[thief.0 as usize].pos = far;
        let events = w.perform(Action::Wait);
        assert!(
            said(&events, &text().hired.scavenger_gone),
            "{}",
            messages(&events)
        );
        assert_eq!(w.item(torch).location, ItemLocation::Gone);
        assert_eq!(w.hire().hands[h].lot, Lot::Gone);
        assert!(!w.actor(thief).alive);
    }
}
