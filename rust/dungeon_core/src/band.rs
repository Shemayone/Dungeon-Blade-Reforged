//! The living under the earth who are not looter gangs.
//!
//! Tomb cultists keep a rite by candlelight in threes to sixes. How a
//! cell meets the looter depends on what the cult makes of them. One in
//! three of its people knows a rite: black fire, and the raising of the
//! fallen as bone-walkers. A cell that lets the looter be will also buy
//! grave goods and sell what the living need.
//!
//! A scavenger is alone, keeps out of the light, and comes up behind
//! the looter to take one small thing out of the pack and run. Caught,
//! it usually gives up, and then it is worth more alive: it gives back
//! what it took, and for five silver says something true about the
//! field.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::camp::{Rumour, RumourTier};
use crate::check::{self, Difficulty};
use crate::entity::{
    Dressing, ItemCategory, ItemId, ItemKind, ItemLocation, Make, StructureId, StructureKind,
};
use crate::faction::{
    pick, Approach, Band, Gang, Mood, ParleyOffer, ParleyView, Standing, REPUTE_MAX,
};
use crate::geom::GridPos;
use crate::loot::{self, Burial, Find, Rank, TombState};
use crate::rules::Skill;
use crate::text::text;
use crate::world::{Event, World};
use crate::wound::Location;

/// What the cult's regard moves its mood roll by, a point.
pub const CULT_SHIFT: i32 = 15;
/// One of a cell in this many knows a rite.
pub const ADEPT_ONE_IN: u32 = 3;
/// Turns of speaking to raise the fallen.
pub const RAISE_TURNS: u32 = 3;
/// How far an adept goes to a body, and how many a cell raises.
pub const RAISE_REACH: u32 = 4;
pub const RAISE_MOST: u8 = 3;
/// What a cultist's black fire does, how far it carries and how many
/// turns pass before the cell throws it again.
pub const BLACK_FIRE: i32 = 5;
pub const FIRE_REACH: (u32, u32) = (2, 6);
pub const FIRE_EVERY: u64 = 5;
/// Turns between the times a cell's chanting carries to the looter.
pub const CHANT_EVERY: u32 = 40;
pub const CHANT_CARRIES: u32 = 30;
/// What a cell asks for its goods, and gives for the looter's, in the
/// hundred of their worth; and the same for a friend.
pub const CULT_ASKS: (u32, u32) = (150, 120);
pub const CULT_GIVES: (u32, u32) = (50, 60);
/// What a cell of the cult has to sell.
pub const CULT_GOODS: [ItemKind; 4] = [
    ItemKind::HealingDraught,
    ItemKind::Antidote,
    ItemKind::OilFlask,
    ItemKind::Torch,
];
/// How near a scavenger starts to creep up, and how near its traces
/// are found.
pub const PROWL: u32 = 20;
pub const TRACES: u32 = 12;
/// Silver for what a scavenger has seen.
pub const RUMOUR_PRICE: u32 = 5;
/// Chances in six that a scavenger who breaks gives up and does not
/// run.
pub const YIELDS_IN_SIX: u32 = 5;

impl World {
    /// What the cult makes of the looter: -3 an enemy, +3 a friend.
    pub fn cult_standing(&self) -> i32 {
        self.cult_standing
    }

    /// Sets what the cult makes of the looter: for scripted runs.
    pub fn set_cult_standing(&mut self, to: i32) {
        self.cult_standing = to.clamp(-REPUTE_MAX, REPUTE_MAX);
    }

    /// Makes a cell of the cult or a lone scavenger of creatures
    /// already set down.
    pub(crate) fn form_other(&mut self, members: &[ActorId], band: Band) -> Option<usize> {
        let leader = *members.first()?;
        let home = self.actor(leader).pos;
        let t = &text().bands;
        // Two cells under one field do not both follow a Mags.
        let mut given = pick(&mut self.rng, &text().living_given);
        for _ in 0..6 {
            if !self.gangs().iter().any(|g| g.leader_name.contains(&given)) {
                break;
            }
            given = pick(&mut self.rng, &text().living_given);
        }
        let (name, leader_name) = match band {
            Band::Cult => (
                pick(&mut self.rng, &t.cult.cells),
                pick(&mut self.rng, &t.cult.titles).replace("{name}", &given),
            ),
            _ => (
                "a scavenger".to_string(),
                pick(&mut self.rng, &t.scavenger.names),
            ),
        };
        let hurt_name = pick(&mut self.rng, &text().living_given);
        self.actors[leader.0 as usize].name = leader_name.clone();
        for m in members {
            let mind = &mut self.actors[m.0 as usize].mind;
            mind.state = State::Idle;
            mind.rest = State::Idle;
            mind.home = home;
        }
        let mut adepts = Vec::new();
        let mut haul = 0;
        let mut pouch = None;
        match band {
            Band::Cult => {
                for m in members {
                    if self.rng.below_incl(ADEPT_ONE_IN - 1) == 0 {
                        adepts.push(*m);
                    }
                }
                // What it has to trade with.
                haul = self.rng.range(30, 120) as u32;
                // Fresh candles, where nobody should be burning any.
                let spot = (-2..=2)
                    .flat_map(|dy| (-2..=2).map(move |dx| home.offset(dx, dy)))
                    .find(|p| {
                        self.is_passable(*p)
                            && self.actor_at(*p).is_none()
                            && self.levels[p.level]
                                .cell(p.x, p.y)
                                .is_some_and(|c| c.structures.is_empty() && c.items.is_empty())
                    });
                if let Some(spot) = spot {
                    self.spawn_structure(StructureKind::Dressing(Dressing::Candles), spot);
                }
            }
            _ => pouch = self.new_container(Some((3, 3))),
        }
        self.gangs.push(Gang {
            name,
            leader_name,
            leader,
            members: members.to_vec(),
            mood: None,
            standing: Standing::Unmet,
            goal: None,
            work: 0,
            home,
            haul,
            demand: 0,
            haggled: false,
            told: false,
            read: false,
            waited: 0,
            hurt_name,
            stuck: 0,
            given_up: Vec::new(),
            band,
            adepts,
            rite: None,
            raised: 0,
            fire_at: 0,
            pouch,
            stolen: None,
        });
        Some(self.gangs.len() - 1)
    }

    /// Sets a cell of the cult down at and around a place.
    pub fn spawn_cult(&mut self, at: GridPos, size: u32) -> Option<usize> {
        let mut members = Vec::new();
        self.muster(at, size as usize, ActorKind::TombCultist, &mut members);
        self.form_band(&members, Band::Cult)
    }

    /// Sets a scavenger down.
    pub fn spawn_scavenger(&mut self, at: GridPos) -> Option<usize> {
        let id = self.spawn_actor(ActorKind::Scavenger, at)?;
        self.form_band(&[id], Band::Scavenger)
    }

    // ---- the cult ------------------------------------------------------

    /// How a cell takes the looter, by what the cult makes of them.
    pub(crate) fn cult_mood(&mut self) -> Mood {
        let regard = self.cult_standing;
        // One who runs her errands is kin, whatever was done before.
        if self.kin_to_her() {
            return Mood::Friendly;
        }
        if regard <= -2 {
            return Mood::Hostile;
        }
        if regard >= 2 {
            return Mood::Friendly;
        }
        match self.play_rng.range(1, 100) + regard * CULT_SHIFT {
            ..=30 => Mood::Hostile,
            31..=50 => Mood::Greedy,
            51..=95 => Mood::Wary,
            96..=100 => Mood::Desperate,
            _ => Mood::Friendly,
        }
    }

    /// A cell left to itself keeps its rite where it was found, and its
    /// chanting carries.
    pub(crate) fn cult_keeps(&mut self, id: ActorId, g: usize, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let leader = self.gangs[g].leader;
        if id != leader {
            let lead = self.actor(leader).pos;
            return if self.actor(leader).alive && here.distance(lead) > 3 {
                self.walk_creature_toward(id, lead, events)
            } else {
                cost::WAIT
            };
        }
        let home = self.gangs[g].home;
        if here.distance(home) > 1 {
            return self.walk_creature_toward(id, home, events);
        }
        self.gangs[g].work += 1;
        let player = self.player().pos;
        if self.gangs[g].work % CHANT_EVERY == 1
            && player.level == here.level
            && player.distance(here) <= CHANT_CARRIES
            && !self.is_visible(here)
        {
            let line = pick(&mut self.play_rng, &text().cult.at_work);
            let dir = self.dir_from_player(here);
            events.push(Event::Message(line.replace("{dir}", &dir)));
        }
        cost::WAIT
    }

    /// The fallen within an adept's reach that could be called up.
    pub(crate) fn body_near(&self, here: GridPos) -> Option<StructureId> {
        self.structures()
            .filter(|(_, s)| {
                !s.gone
                    && matches!(s.kind, StructureKind::Remains | StructureKind::DeadLooter)
                    && s.pos.level == here.level
                    && s.pos.distance(here) <= RAISE_REACH
                    && self.actor_at(s.pos).is_none()
                    && self.in_plain_view(here, s.pos)
            })
            .min_by_key(|(_, s)| s.pos.distance(here))
            .map(|(id, _)| id)
    }

    /// A cultist at war who knows a rite uses it: the fallen are
    /// raised, and black fire is thrown. `None` leaves the turn to
    /// steel.
    pub(crate) fn cult_rite(
        &mut self,
        id: ActorId,
        g: usize,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        if !self.gangs[g].adepts.contains(&id) {
            return None;
        }
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level != player.level {
            return None;
        }
        let far = here.distance(player);
        let t = &text().bands.cult;
        match self.gangs[g].rite {
            Some((body, who, turns)) if who == id => {
                if self.structure(body).gone {
                    self.gangs[g].rite = None;
                    return None;
                }
                if turns + 1 < RAISE_TURNS {
                    self.gangs[g].rite = Some((body, who, turns + 1));
                    return Some(cost::WAIT);
                }
                self.gangs[g].rite = None;
                self.gangs[g].raised += 1;
                let at = self.structure(body).pos;
                // What it had on it stays where it lay.
                if let Some(c) = self.structure(body).container {
                    for (item, _, _) in self.container(c).items() {
                        self.detach(item);
                        self.reattach(item, ItemLocation::Ground(at), None);
                    }
                }
                self.remove_structure(body);
                let spot = if self.actor_at(at).is_none() {
                    Some(at)
                } else {
                    crate::field::free_beside(self, at)
                };
                if let Some(risen) = spot.and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p)) {
                    self.actors[risen.0 as usize].revealed = true;
                    self.start_hunting(risen, false, events);
                    if self.is_visible(at) {
                        events.push(Event::Message(pick(&mut self.play_rng, &t.raise_done)));
                    } else {
                        let line = pick(&mut self.play_rng, &text().cult.work_done);
                        let dir = self.dir_from_player(at);
                        events.push(Event::Message(line.replace("{dir}", &dir)));
                    }
                }
                return Some(cost::WAIT);
            }
            Some(_) => {}
            None => {
                if self.gangs[g].raised < RAISE_MOST && far > 1 {
                    if let Some(body) = self.body_near(here) {
                        self.gangs[g].rite = Some((body, id, 0));
                        if self.is_visible(here) {
                            events.push(Event::Message(pick(&mut self.play_rng, &t.raise_begin)));
                        }
                        return Some(cost::WAIT);
                    }
                }
            }
        }
        if !self.barrier_between(here, self.player().pos)
            && self.turn() >= self.gangs[g].fire_at
            && (FIRE_REACH.0..=FIRE_REACH.1).contains(&far)
            && self.creature_sees_player(id)
        {
            self.gangs[g].fire_at = self.turn() + FIRE_EVERY;
            events.push(Event::Message(pick(&mut self.play_rng, &t.black_fire)));
            if !self.arcane_deflect(events) {
                self.hurt_player(BLACK_FIRE, Location::Body, ActorKind::TombCultist, events);
            }
            return Some(cost::WAIT);
        }
        None
    }

    /// A blow at the one who is speaking breaks the words.
    pub(crate) fn rite_broken(&mut self, g: usize, target: ActorId, events: &mut Vec<Event>) {
        if self.gangs[g].rite.is_some_and(|(_, who, _)| who == target) {
            self.gangs[g].rite = None;
            events.push(Event::Message(pick(
                &mut self.play_rng,
                &text().bands.cult.raise_broken,
            )));
        }
    }

    fn cult_price(&self, g: usize, kind: ItemKind) -> u32 {
        let friend = self.gangs[g].standing == Standing::Friends;
        let asks = if friend { CULT_ASKS.1 } else { CULT_ASKS.0 };
        (Find::plain(kind).value().max(1) as u32 * asks).div_ceil(100)
    }

    fn cult_pays(&self, g: usize, item: ItemId) -> u32 {
        let friend = self.gangs[g].standing == Standing::Friends;
        let gives = if friend { CULT_GIVES.1 } else { CULT_GIVES.0 };
        self.true_value(item) / 10 * gives / 100
    }

    /// The best of the grave goods in the pack, for a cell to bid on.
    fn cult_wants(&self) -> Vec<ItemId> {
        let Some(bag) = self.player_bag() else {
            return Vec::new();
        };
        let mut goods: Vec<ItemId> = self
            .container(bag)
            .items()
            .into_iter()
            .map(|(id, _, _)| id)
            .filter(|id| {
                let item = self.item(*id);
                item.kind.category() == ItemCategory::Loot && item.kind != ItemKind::Coins
            })
            .collect();
        goods.sort_by_key(|id| std::cmp::Reverse(self.true_value(*id)));
        goods.truncate(3);
        goods
    }

    /// What a cell at peace with the looter sells and buys.
    pub(crate) fn cult_trade(&self, g: usize) -> Vec<ParleyOffer> {
        let purse = self.purse() / 10;
        let coin = self.gangs[g].haul;
        let mut rows = Vec::new();
        for kind in CULT_GOODS {
            let price = self.cult_price(g, kind);
            rows.push(ParleyOffer {
                approach: Approach::Buy(kind),
                label: format!("Buy {}: {price} silver", with_article(kind.name())),
                note: if purse >= price {
                    String::new()
                } else {
                    "You do not carry that much.".into()
                },
                live: purse >= price,
            });
        }
        for item in self.cult_wants() {
            let price = self.cult_pays(g, item);
            if price == 0 {
                continue;
            }
            rows.push(ParleyOffer {
                approach: Approach::Sell(item),
                label: format!(
                    "Sell them the {}: {price} silver",
                    self.item(item).display_name()
                ),
                note: if coin >= price {
                    "No questions about where it lay.".into()
                } else {
                    "They have not that much silver by them.".into()
                },
                live: coin >= price,
            });
        }
        rows
    }

    pub(crate) fn cult_sells(&mut self, g: usize, kind: ItemKind, events: &mut Vec<Event>) -> u32 {
        let t = &text().bands.cult;
        let price = self.cult_price(g, kind);
        let slots = |world: &World, line: String, item: &str| {
            world
                .slots(g, &line)
                .replace("{item}", item)
                .replace("{price}", &price.to_string())
        };
        if self.purse() < price * 10 {
            let line = pick(&mut self.play_rng, &t.no_coin);
            events.push(Event::Message(slots(self, line, "")));
            return cost::FREE;
        }
        let banked = std::mem::take(&mut self.camp.banked);
        self.pay(price * 10, events);
        self.camp.banked = banked;
        self.gangs[g].haul += price;
        let line = pick(&mut self.play_rng, &t.bought);
        events.push(Event::Message(slots(
            self,
            line,
            &with_article(kind.name()),
        )));
        self.hand(Find::plain(kind), events);
        events.push(Event::Paid);
        let here = self.player().pos;
        self.talked(here, 1, events)
    }

    pub(crate) fn cult_buys(&mut self, g: usize, item: ItemId, events: &mut Vec<Event>) -> u32 {
        if !self.cult_wants().contains(&item) {
            events.push(Event::Message("They have no use for that.".into()));
            return cost::FREE;
        }
        let price = self.cult_pays(g, item);
        if price == 0 || self.gangs[g].haul < price {
            events.push(Event::Message(
                "They have not that much silver by them.".into(),
            ));
            return cost::FREE;
        }
        let name = format!("the {}", self.item(item).display_name());
        self.destroy_item(item);
        self.gangs[g].haul -= price;
        self.earn(price * 10, events);
        let line = pick(&mut self.play_rng, &text().bands.cult.sold);
        let line = self
            .slots(g, &line)
            .replace("{item}", &name)
            .replace("{price}", &price.to_string());
        events.push(Event::Message(crate::camp::sentence(&line)));
        events.push(Event::Paid);
        let here = self.player().pos;
        self.talked(here, 1, events)
    }

    /// The screen's heading for a cell of the cult or for a scavenger.
    pub(crate) fn band_view(
        &self,
        g: usize,
        alive: usize,
        mood: &str,
        standing: &str,
    ) -> ParleyView {
        let gang = &self.gangs[g];
        let purse = crate::camp::silver(self.purse());
        let t = &text().bands;
        match gang.band {
            Band::Cult => {
                let regard = match self.cult_standing {
                    i32::MIN..=-2 => 0,
                    -1 => 1,
                    0 => 2,
                    1 => 3,
                    _ => 4,
                };
                ParleyView {
                    gang: g,
                    title: format!("{} of {}", gang.leader_name, gang.name),
                    about: format!(
                        "{} {mood}{standing}",
                        t.cult.about[0].replace("{n}", &alive.to_string())
                    ),
                    means: format!(
                        "Your purse: {purse} silver   To {} you are {}",
                        text().term("faction_cult"),
                        t.cult.standing[regard]
                    ),
                }
            }
            _ => ParleyView {
                gang: g,
                title: gang.leader_name.clone(),
                about: t.scavenger.about[0].clone(),
                means: format!("Your purse: {purse} silver"),
            },
        }
    }

    /// What one of a cell, or a scavenger, had on them.
    pub(crate) fn band_drops(&mut self, g: usize, at: GridPos) {
        let mut finds = vec![Find {
            count: self.play_rng.range(2, 12) as u32,
            make: Some(Make::Silver),
            ..Find::plain(ItemKind::Coins)
        }];
        match self.gangs[g].band {
            Band::Scavenger => {
                finds.push(Find::plain(ItemKind::Dagger));
                let tools = [
                    ItemKind::Crowbar,
                    ItemKind::Rope,
                    ItemKind::Chalk,
                    ItemKind::Shovel,
                ];
                finds.push(Find::plain(
                    tools[self.play_rng.below_incl(tools.len() as u32 - 1) as usize],
                ));
                // Up to three small things picked up behind others.
                let small = self.play_rng.range(0, 3) as usize;
                let burial = Burial::new(Rank::Commoner, 1, TombState::Damp);
                let picked: Vec<Find> = loot::goods(&mut self.play_rng, burial)
                    .into_iter()
                    .filter(|f| f.kind.grid_size() == (1, 1) && f.kind != ItemKind::Coins)
                    .take(small)
                    .collect();
                finds.extend(picked);
            }
            _ => {
                if self.play_rng.percent(30) {
                    finds.push(Find::plain(ItemKind::Dagger));
                }
                if self.play_rng.percent(20) {
                    finds.push(Find::plain(ItemKind::Torch));
                }
            }
        }
        let bare = self.levels[at.level]
            .cell(at.x, at.y)
            .is_some_and(|c| c.structures.is_empty());
        if bare {
            let body = self.spawn_structure(StructureKind::Remains, at);
            self.stock(body, finds);
        } else {
            for find in finds {
                self.put(find, ItemLocation::Ground(at));
            }
        }
        // What a scavenger took from the looter falls with them.
        if let Some(pouch) = self.gangs[g].pouch {
            for (item, _, _) in self.container(pouch).items() {
                self.detach(item);
                self.reattach(item, ItemLocation::Ground(at), None);
            }
            self.gangs[g].stolen = None;
        }
    }

    // ---- the scavenger -------------------------------------------------

    fn scavenger_line(&self, g: usize, line: &str) -> String {
        let gang = &self.gangs[g];
        let item = gang
            .stolen
            .map(|i| self.item(i).display_name())
            .unwrap_or_default();
        line.replace("{name}", &gang.leader_name)
            .replace("{item}", &item)
    }

    /// The smallest, dearest thing in the pack.
    fn worth_stealing(&self) -> Option<ItemId> {
        let bag = self.player_bag()?;
        self.container(bag)
            .items()
            .into_iter()
            .map(|(id, _, _)| id)
            .filter(|id| {
                let item = self.item(*id);
                self.item_size(*id) == (1, 1) && !item.lit && item.container.is_none()
            })
            .max_by_key(|id| self.true_value(*id))
    }

    /// A scavenger that has not been caught keeps out of the light and
    /// creeps up on the looter's pack.
    pub(crate) fn scavenger_prowls(
        &mut self,
        id: ActorId,
        g: usize,
        events: &mut Vec<Event>,
    ) -> u32 {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level != player.level || self.player().health.is_down() {
            return cost::WAIT;
        }
        let far = here.distance(player);
        if far > PROWL {
            return cost::WAIT;
        }
        if !self.gangs[g].told && far <= TRACES && !self.is_visible(here) {
            self.gangs[g].told = true;
            let line = pick(&mut self.play_rng, &text().bands.scavenger.tell);
            events.push(Event::Message(line));
        }
        if far > 1 {
            return self.walk_creature_toward(id, player, events);
        }
        self.theft(id, g, events);
        cost::WAIT
    }

    /// A hand in the pack: Detection against quick fingers.
    fn theft(&mut self, id: ActorId, g: usize, events: &mut Vec<Event>) {
        let t = &text().bands.scavenger;
        let here = self.actor(id).pos;
        let unseen = !self.is_visible(here);
        self.actors[id.0 as usize].revealed = true;
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            if unseen {
                Difficulty::Hard
            } else {
                Difficulty::Standard
            },
            Vec::new(),
        );
        let caught = result.success;
        events.push(Event::Check(result));
        self.stop_travel(&mut Vec::new());
        if caught {
            events.push(Event::Message(pick(&mut self.play_rng, &t.caught)));
            let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6);
            if roll > crate::faction::SCAVENGER_MORALE {
                self.scavenger_yields(g, events);
            } else {
                events.push(Event::Message(pick(&mut self.play_rng, &t.flees)));
                self.send_off(g);
            }
            return;
        }
        match (self.worth_stealing(), self.gangs[g].pouch) {
            (Some(item), Some(pouch)) => {
                self.detach(item);
                self.reattach(item, ItemLocation::Container(pouch), None);
                self.gangs[g].stolen = Some(item);
                let line = pick(&mut self.play_rng, &t.theft);
                events.push(Event::Message(self.scavenger_line(g, &line)));
            }
            _ => events.push(Event::Message(pick(&mut self.play_rng, &t.nothing_to_take))),
        }
        self.send_off(g);
    }

    /// The scavenger gives up, and can be spoken with.
    pub(crate) fn scavenger_yields(&mut self, g: usize, events: &mut Vec<Event>) {
        let t = &self.basic_temper(&self.gangs[g].leader_name).scavenger;
        let lines = if self.gangs[g].stolen.is_some() {
            &t.yields_with
        } else {
            &t.yields
        };
        let line = pick(&mut self.play_rng, lines);
        events.push(Event::Message(self.scavenger_line(g, &line)));
        self.gangs[g].standing = Standing::Truce;
        self.gangs[g].mood = Some(Mood::Desperate);
        let id = self.gangs[g].leader;
        let actor = &mut self.actors[id.0 as usize];
        actor.revealed = true;
        actor.mind.state = State::Idle;
        actor.mind.rest = State::Idle;
        self.talking = Some(g);
        self.stop_travel(&mut Vec::new());
        events.push(Event::Parley);
    }

    /// Hurt, its nerve gone: it usually gives up, and otherwise runs.
    pub(crate) fn scavenger_breaks(&mut self, g: usize, events: &mut Vec<Event>) {
        if self.play_rng.range(1, 6) as u32 <= YIELDS_IN_SIX {
            self.scavenger_yields(g, events);
        } else {
            let line = pick(&mut self.play_rng, &text().bands.scavenger.flees);
            events.push(Event::Message(line));
            self.send_off(g);
        }
    }

    pub(crate) fn scavenger_offers(&self, g: usize) -> Vec<ParleyOffer> {
        let gang = &self.gangs[g];
        let purse = self.purse() / 10;
        let mut rows = Vec::new();
        if let Some(item) = gang.stolen {
            rows.push(ParleyOffer {
                approach: Approach::TakeBack,
                label: format!("Take back your {}", self.item(item).display_name()),
                note: String::new(),
                live: true,
            });
        }
        rows.push(ParleyOffer {
            approach: Approach::Rumour,
            label: format!("Ask what they have seen: {RUMOUR_PRICE} silver"),
            note: if gang.haggled {
                "They have said what they know.".into()
            } else if purse < RUMOUR_PRICE {
                "You do not carry that much.".into()
            } else {
                "A scavenger watches every mound from the long grass.".into()
            },
            live: !gang.haggled && purse >= RUMOUR_PRICE,
        });
        let wage = self.scavenger_wage() / 10;
        let asked = self.scavenger_for_hire(gang.leader);
        rows.push(ParleyOffer {
            approach: Approach::Hire,
            label: format!("Hire them to carry: {wage} silver a day"),
            live: asked.is_ok(),
            note: asked.err().unwrap_or_else(|| {
                "Empathy, and hard. They know every way out, and some of them use it.".into()
            }),
        });
        rows.push(ParleyOffer {
            approach: Approach::Leave,
            label: "Let them go".into(),
            note: String::new(),
            live: true,
        });
        rows
    }

    pub(crate) fn scavenger_gives_back(&mut self, g: usize, events: &mut Vec<Event>) -> u32 {
        let Some(item) = self.gangs[g].stolen else {
            return cost::FREE;
        };
        let line = pick(&mut self.play_rng, &text().bands.scavenger.gives_back);
        events.push(Event::Message(self.scavenger_line(g, &line)));
        self.gangs[g].stolen = None;
        let fits = self
            .carried_storages()
            .into_iter()
            .any(|c| self.move_to_container(item, c, None));
        if !fits {
            let here = self.player().pos;
            self.detach(item);
            self.reattach(item, ItemLocation::Ground(here), None);
            events.push(Event::Message(
                "It does not fit in what you carry. It lies at your feet.".into(),
            ));
        }
        cost::WAIT
    }

    /// Five silver for something true about a mound.
    pub(crate) fn scavenger_tells(&mut self, g: usize, events: &mut Vec<Event>) -> u32 {
        let t = &text().bands.scavenger;
        if self.gangs[g].haggled || self.mounds.is_empty() {
            let line = pick(&mut self.play_rng, &t.nothing_known);
            events.push(Event::Message(self.scavenger_line(g, &line)));
            self.gangs[g].haggled = true;
            return cost::FREE;
        }
        if self.purse() < RUMOUR_PRICE * 10 {
            let line = pick(&mut self.play_rng, &t.no_coin);
            events.push(Event::Message(self.scavenger_line(g, &line)));
            return cost::FREE;
        }
        let banked = std::mem::take(&mut self.camp.banked);
        self.pay(RUMOUR_PRICE * 10, events);
        self.camp.banked = banked;
        self.gangs[g].haggled = true;
        let fresh: Vec<usize> = (0..self.mounds.len())
            .filter(|m| !self.camp.rumours.iter().any(|r| r.mound == *m && r.truth))
            .collect();
        let pool = if fresh.is_empty() {
            (0..self.mounds.len()).collect()
        } else {
            fresh
        };
        let mound = pool[self.play_rng.below_incl(pool.len() as u32 - 1) as usize];
        let place = self.mound_place(mound);
        let state = crate::camp::rumoured(self.mounds[mound].1);
        let line = pick(&mut self.play_rng, &t.rumour);
        let line = self
            .scavenger_line(g, &line)
            .replace("{mound}", &crate::camp::sentence(&place))
            .replace("{state}", state);
        events.push(Event::Message(line));
        let day = (self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32 + 1;
        self.camp.rumours.push(Rumour::known(
            crate::camp::sentence(&format!("{place} is {state}.")),
            mound,
            RumourTier::DiggersWord,
            day,
        ));
        events.push(Event::Paid);
        let here = self.player().pos;
        self.talked(here, 2, events)
    }
}

/// A thing as it is spoken of the first time: with an article, unless
/// there are several of it.
pub(crate) fn as_found(item: &crate::entity::Item) -> String {
    let name = item.display_name();
    if item.count > 1 || name.ends_with('s') || name.starts_with(|c: char| c.is_ascii_digit()) {
        name
    } else {
        with_article(&name)
    }
}

pub(crate) fn with_article(name: &str) -> String {
    if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {name}")
    } else {
        format!("a {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::fight::Blow;
    use crate::world::{Interaction, InteractionTarget};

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
        w.earn(1000 - purse.min(1000), &mut Vec::new());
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
        // Everything between the slots of a line has to be there.
        lines.iter().any(|l| {
            l.split('{')
                .map(|part| part.split_once('}').map_or(part, |(_, rest)| rest))
                .all(|part| all.contains(part))
        })
    }

    /// The looter's skill and the dice set so a check cannot fail, or
    /// cannot succeed.
    fn sure(w: &mut World, skill: Skill, good: bool) {
        let c = &mut w.player_mut().character;
        let budget = 100_000;
        if good {
            c.set_attribute(skill.attribute(), 5, budget);
            c.set_skill(skill, 6, budget);
        } else {
            c.set_skill(skill, 0, budget);
            c.set_attribute(skill.attribute(), 1, budget);
        }
        let want = if good { (6, 6) } else { (2, 1) };
        let seed = (0..100_000u64)
            .find(|seed| {
                let mut rng = crate::rng::Rng::new(*seed);
                (rng.range(1, 6), rng.range(1, 6)) == want
            })
            .expect("some seed rolls that");
        w.play_rng = crate::rng::Rng::new(seed);
    }

    fn strike(w: &mut World, target: ActorId) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(target),
            Interaction::Attack(Blow::Strike),
        ))
    }

    fn in_pack(w: &World, id: ItemId) -> bool {
        w.player_bag()
            .is_some_and(|bag| w.container(bag).items().iter().any(|(i, _, _)| *i == id))
    }

    // ---- the cult ------------------------------------------------------

    #[test]
    fn a_cell_is_three_to_six_in_hoods_with_candles_and_one_in_three_knows_a_rite() {
        let (mut adepts, mut all) = (0, 0);
        for seed in 0..40 {
            let mut w = hall();
            w.rng = crate::rng::Rng::new(seed);
            let g = w.spawn_cult(at(20, 2), 6).expect("room for a cell");
            let gang = &w.gangs()[g];
            assert_eq!(gang.band, Band::Cult);
            assert_eq!(gang.members.len(), 6);
            assert!(gang
                .members
                .iter()
                .all(|m| w.actor(*m).kind == ActorKind::TombCultist));
            assert!(text().bands.cult.cells.contains(&gang.name));
            assert!(!gang.leader_name.contains('{'));
            assert!((30..=120).contains(&gang.haul));
            assert!(w
                .structures()
                .any(|(_, s)| s.kind == StructureKind::Dressing(Dressing::Candles)));
            assert!(gang.goal.is_none(), "a cell is after no tomb");
            adepts += gang.adepts.len();
            all += 6;
        }
        assert!((60..=100).contains(&adepts), "{adepts} of {all}");
    }

    #[test]
    fn how_a_cell_takes_the_looter_follows_what_the_cult_makes_of_them() {
        let mut w = hall();
        w.set_cult_standing(-2);
        assert!((0..50).all(|_| w.cult_mood() == Mood::Hostile));
        w.set_cult_standing(3);
        assert!((0..50).all(|_| w.cult_mood() == Mood::Friendly));
        // A stranger: three in ten are set on at once.
        w.set_cult_standing(0);
        let mut seen = std::collections::HashMap::new();
        for _ in 0..4000 {
            *seen.entry(w.cult_mood()).or_insert(0u32) += 1;
        }
        let share = |m: Mood| seen.get(&m).copied().unwrap_or(0) as f64 / 40.0;
        assert!((share(Mood::Hostile) - 30.0).abs() < 3.0);
        assert!((share(Mood::Greedy) - 20.0).abs() < 3.0);
        assert!((share(Mood::Wary) - 45.0).abs() < 3.0);
        assert!(share(Mood::Friendly) == 0.0);
        // One who has given: fewer knives, and now and then a welcome.
        w.set_cult_standing(1);
        let mut seen = std::collections::HashMap::new();
        for _ in 0..4000 {
            *seen.entry(w.cult_mood()).or_insert(0u32) += 1;
        }
        let share = |m: Mood| seen.get(&m).copied().unwrap_or(0) as f64 / 40.0;
        assert!((share(Mood::Hostile) - 15.0).abs() < 3.0);
        assert!((share(Mood::Friendly) - 15.0).abs() < 3.0);
    }

    /// A cell of four down the hall in the mood given, and seen.
    fn cell(mood: Mood) -> (World, usize) {
        let mut w = hall();
        let g = w.spawn_cult(at(14, 2), 4).expect("room for a cell");
        w.set_gang_mood(g, mood);
        w.refresh_sight();
        (w, g)
    }

    #[test]
    fn an_offering_buys_a_truce_and_a_name_with_the_cult() {
        let (mut w, g) = cell(Mood::Greedy);
        let events = w.perform(Action::Wait);
        assert!(
            said(&events, &w.voice(g).open.greedy),
            "{}",
            messages(&events)
        );
        assert_eq!(w.gangs()[g].standing, Standing::Parley);
        assert!(w.gangs()[g].demand >= 10);
        let purse = w.purse();
        let events = w.perform(Action::Parley(Approach::Pay));
        assert!(said(&events, &w.voice(g).paid), "{}", messages(&events));
        assert_eq!(w.gangs()[g].standing, Standing::Truce);
        assert_eq!(w.cult_standing(), 1);
        assert_eq!(w.repute(), 0, "the gangs neither know nor care");
        assert!(w.purse() < purse);
        // Under truce a cell trades.
        let offers = w.parley_offers();
        assert!(offers
            .iter()
            .any(|o| o.approach == Approach::Buy(ItemKind::HealingDraught)));
        // A blow at them now is known to all of the cult.
        let victim = w.gangs()[g].members[1];
        w.player_mut().pos = w.actor(victim).pos.offset(-1, 0);
        let free = w
            .actor_at(w.player().pos)
            .is_none_or(|a| a == ActorId::PLAYER);
        assert!(free);
        let events = strike(&mut w, victim);
        assert!(said(&events, &w.voice(g).betrayed), "{}", messages(&events));
        assert!(w.cult_standing() <= -1, "{}", w.cult_standing());
        // At war, unless the blow broke them outright.
        assert!(matches!(
            w.gangs()[g].standing,
            Standing::Foes | Standing::Routed
        ));
    }

    #[test]
    fn a_cell_sells_what_the_living_need_and_buys_grave_goods() {
        let (mut w, g) = cell(Mood::Friendly);
        w.perform(Action::Wait);
        assert_eq!(w.gangs()[g].standing, Standing::Friends);
        let ring = w
            .hand(Find::plain(ItemKind::Ring), &mut Vec::new())
            .unwrap();
        let offers = w.parley_offers();
        let label = |a: Approach| {
            offers
                .iter()
                .find(|o| o.approach == a)
                .map(|o| o.label.clone())
                .unwrap_or_default()
        };
        // A friend pays six parts in five of the worth, and is given
        // three in five for what they bring.
        let draught = Find::plain(ItemKind::HealingDraught).value() as u32;
        let price = (draught * CULT_ASKS.1).div_ceil(100);
        assert!(
            label(Approach::Buy(ItemKind::HealingDraught)).ends_with(&format!("{price} silver")),
            "{}",
            label(Approach::Buy(ItemKind::HealingDraught))
        );
        let (purse, coin) = (w.purse(), w.gangs()[g].haul);
        let events = w.perform(Action::Parley(Approach::Buy(ItemKind::HealingDraught)));
        assert!(
            said(&events, &text().bands.cult.bought),
            "{}",
            messages(&events)
        );
        assert_eq!(w.purse(), purse - price * 10);
        assert_eq!(w.gangs()[g].haul, coin + price);
        let bag = w.player_bag().unwrap();
        assert!(w
            .container(bag)
            .items()
            .iter()
            .any(|(i, _, _)| w.item(*i).kind == ItemKind::HealingDraught));

        let gives = w.true_value(ring) / 10 * CULT_GIVES.1 / 100;
        assert!(gives > 0);
        assert!(label(Approach::Sell(ring)).ends_with(&format!("{gives} silver")));
        w.gangs[g].haul = gives + 5;
        let purse = w.purse();
        let events = w.perform(Action::Parley(Approach::Sell(ring)));
        assert!(
            said(&events, &text().bands.cult.sold),
            "{}",
            messages(&events)
        );
        assert_eq!(w.purse(), purse + gives * 10);
        assert_eq!(w.gangs()[g].haul, 5);
        assert!(!in_pack(&w, ring));
        // They cannot buy what they have no silver for.
        let torc = w
            .hand(Find::plain(ItemKind::Ring), &mut Vec::new())
            .unwrap();
        w.gangs[g].haul = 0;
        let row = w
            .parley_offers()
            .into_iter()
            .find(|o| o.approach == Approach::Sell(torc))
            .unwrap();
        assert!(!row.live);
    }

    #[test]
    fn an_adept_throws_black_fire_and_not_twice_in_a_breath() {
        let mut w = hall();
        let g = w.spawn_cult(at(12, 2), 1).unwrap();
        let adept = w.gangs()[g].leader;
        w.gangs[g].adepts = vec![adept];
        w.gangs[g].standing = Standing::Foes;
        w.refresh_sight();
        let before = w.player().stamina;
        let mut events = Vec::new();
        let spent = w.cult_rite(adept, g, &mut events);
        assert!(spent.is_some());
        assert!(
            said(&events, &text().bands.cult.black_fire),
            "{}",
            messages(&events)
        );
        let hurt = w.player().stamina < before || !w.player().health.wounds.is_empty();
        assert!(hurt, "five damage lands somewhere");
        // Not again for five turns, and never from one who knows no rite.
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_none());
        w.gangs[g].fire_at = 0;
        w.gangs[g].adepts.clear();
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_none());
        // Nor at arm's length, nor from across the hall.
        w.gangs[g].adepts = vec![adept];
        w.actors[adept.0 as usize].pos = at(9, 2);
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_none());
        w.actors[adept.0 as usize].pos = at(20, 2);
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_none());
    }

    #[test]
    fn the_fallen_are_raised_in_three_turns_unless_the_words_are_broken() {
        let mut w = hall();
        let g = w.spawn_cult(at(20, 2), 1).unwrap();
        let adept = w.gangs()[g].leader;
        w.gangs[g].adepts = vec![adept];
        w.gangs[g].standing = Standing::Foes;
        w.gangs[g].fire_at = u64::MAX;
        let body = w.spawn_structure(StructureKind::Remains, at(18, 2));
        w.stock(body, vec![Find::plain(ItemKind::Dagger)]);
        w.refresh_sight();
        let walkers = |w: &World| {
            w.actors()
                .filter(|(_, a)| a.alive && a.kind == ActorKind::BoneWalker)
                .count()
        };
        let mut events = Vec::new();
        for turn in 0..RAISE_TURNS {
            assert_eq!(walkers(&w), 0, "not before turn {turn}");
            assert!(w.cult_rite(adept, g, &mut events).is_some());
        }
        // Begun, spoken over for three turns, and it stands.
        assert!(w.cult_rite(adept, g, &mut events).is_some());
        assert_eq!(walkers(&w), 1);
        assert!(w.structure(body).gone);
        assert_eq!(w.gangs()[g].raised, 1);
        let risen = w.actor_at(at(18, 2)).expect("where it lay");
        assert_eq!(w.actor(risen).kind, ActorKind::BoneWalker);
        // What it had on it lies where it lay.
        assert!(w.levels[1]
            .cell(18, 2)
            .unwrap()
            .items
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::Dagger));

        // A second body, and a blow at the one who speaks.
        let again = w.spawn_structure(StructureKind::DeadLooter, at(22, 2));
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_some());
        assert_eq!(w.gangs()[g].rite.map(|r| r.0), Some(again));
        let mut events = Vec::new();
        w.gang_struck(adept, &mut events);
        assert!(w.gangs()[g].rite.is_none());
        assert!(said(&events, &text().bands.cult.raise_broken));
        // A cell raises three and no more.
        w.gangs[g].raised = RAISE_MOST;
        assert!(w.cult_rite(adept, g, &mut Vec::new()).is_none());
        assert!(!w.structure(again).gone);
    }

    #[test]
    fn a_cell_left_alone_keeps_its_place_and_its_chanting_carries() {
        let mut w = hall();
        let g = w.spawn_cult(at(26, 2), 3).unwrap();
        w.set_gang_mood(g, Mood::Wary);
        // Out of sight of them and they of the looter: a wall between.
        for y in 1..=3 {
            w.levels[1].set_tile(
                16,
                y,
                crate::tile::Tile::Wall(crate::tile::WallPiece::Horizontal(0)),
            );
        }
        w.player_mut().pos = at(2, 2);
        w.refresh_sight();
        let home = w.gangs()[g].home;
        let mut heard = false;
        for _ in 0..CHANT_EVERY + 2 {
            let events = w.perform(Action::Wait);
            heard |= said(&events, &text().cult.at_work);
        }
        assert!(heard, "chanting, where nobody should be");
        assert_eq!(w.gangs()[g].standing, Standing::Unmet);
        let leader = w.gangs()[g].leader;
        assert!(w.actor(leader).pos.distance(home) <= 1);
    }

    // ---- the scavenger -------------------------------------------------

    /// A scavenger down the hall and a ring in the looter's pack.
    fn prey() -> (World, usize, ItemId) {
        let mut w = hall();
        let ring = w
            .hand(Find::plain(ItemKind::Ring), &mut Vec::new())
            .unwrap();
        assert!(in_pack(&w, ring));
        let g = w.spawn_scavenger(at(14, 2)).expect("room for one");
        w.refresh_sight();
        // Whatever in the pack is small and dearest is what it is after.
        let prize = w.worth_stealing().unwrap_or(ring);
        (w, g, prize)
    }

    fn creep_up(w: &mut World, g: usize) -> Vec<Event> {
        let thief = w.gangs()[g].leader;
        let mut all = Vec::new();
        for _ in 0..20 {
            if w.gangs()[g].standing != Standing::Unmet {
                break;
            }
            let mut events = Vec::new();
            w.scavenger_prowls(thief, g, &mut events);
            all.extend(events);
        }
        all
    }

    #[test]
    fn a_scavenger_is_one_alone_without_a_light() {
        let (w, g, _) = prey();
        let gang = &w.gangs()[g];
        assert_eq!(gang.band, Band::Scavenger);
        assert_eq!(gang.members.len(), 1);
        assert!(text().bands.scavenger.names.contains(&gang.leader_name));
        assert!(w.gang_lights().is_empty());
    }

    #[test]
    fn unnoticed_it_takes_the_dearest_small_thing_and_runs() {
        let (mut w, g, ring) = prey();
        sure(&mut w, Skill::Detection, false);
        let events = creep_up(&mut w, g);
        assert!(
            said(&events, &text().bands.scavenger.theft),
            "{}",
            messages(&events)
        );
        assert!(messages(&events).contains(&w.item(ring).display_name()));
        assert!(!in_pack(&w, ring));
        assert_eq!(w.gangs()[g].stolen, Some(ring));
        assert_eq!(w.gangs()[g].standing, Standing::Routed);
        let thief = w.gangs()[g].leader;
        assert_eq!(w.actor(thief).mind.state, State::Fleeing);
        // Run down and killed, it has the ring on it, with its own
        // dagger, a tool and a little silver.
        let fell = w.actor(thief).pos;
        w.gang_drops(thief, fell);
        assert_eq!(w.item(ring).location, ItemLocation::Ground(fell));
        let body = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Remains && s.pos == fell)
            .map(|(_, s)| s.container.unwrap())
            .expect("what is left of it");
        let had: Vec<ItemKind> = w
            .container(body)
            .items()
            .iter()
            .map(|(i, _, _)| w.item(*i).kind)
            .collect();
        assert!(had.contains(&ItemKind::Dagger) && had.contains(&ItemKind::Coins));
        assert!(had.iter().any(|k| k.category() == ItemCategory::Tool));
    }

    #[test]
    fn noticed_it_usually_gives_up_and_is_worth_more_alive() {
        let (mut yielded, mut fled) = (0, 0);
        for seed in 0..60u64 {
            let (mut w, g, ring) = prey();
            sure(&mut w, Skill::Detection, true);
            // The same dice for the check, then others for its nerve.
            let thief = w.gangs()[g].leader;
            w.actors[thief.0 as usize].pos = at(9, 2);
            let mut events = Vec::new();
            w.theft(thief, g, &mut events);
            let _ = seed;
            assert!(said(&events, &text().bands.scavenger.caught));
            assert!(in_pack(&w, ring), "nothing was taken");
            match w.gangs()[g].standing {
                Standing::Truce => {
                    yielded += 1;
                    assert!(said(
                        &events,
                        &w.basic_temper(&w.gangs[g].leader_name).scavenger.yields
                    ));
                    assert!(w.parley().is_some());
                }
                Standing::Routed => fled += 1,
                other => panic!("{other:?}"),
            }
            // Other dice the next time round.
            if yielded + fled == 1 {
                break;
            }
        }
        assert_eq!(yielded + fled, 1);
        // Over many catches: about seven in ten give up.
        let (mut yielded, mut all) = (0, 0);
        for seed in 0..300u64 {
            let (mut w, g, _) = prey();
            w.play_rng = crate::rng::Rng::new(seed);
            let c = &mut w.player_mut().character;
            c.set_attribute(Skill::Detection.attribute(), 5, 100_000);
            c.set_skill(Skill::Detection, 6, 100_000);
            let thief = w.gangs()[g].leader;
            w.actors[thief.0 as usize].pos = at(9, 2);
            let mut events = Vec::new();
            w.theft(thief, g, &mut events);
            if said(&events, &text().bands.scavenger.caught) {
                all += 1;
                yielded += u32::from(w.gangs()[g].standing == Standing::Truce);
            }
        }
        assert!(all > 200, "{all}");
        let share = yielded * 100 / all;
        assert!((62..=82).contains(&share), "{share} in the hundred");
    }

    #[test]
    fn hurt_it_gives_back_what_it_took() {
        let (mut w, g, ring) = prey();
        sure(&mut w, Skill::Detection, false);
        creep_up(&mut w, g);
        assert_eq!(w.gangs()[g].stolen, Some(ring));
        // Caught up with, and its nerve gone.
        let mut gave = false;
        for seed in 0..20 {
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.scavenger_breaks(g, &mut events);
            if w.gangs()[g].standing == Standing::Truce {
                assert!(said(
                    &events,
                    &w.basic_temper(&w.gangs[g].leader_name)
                        .scavenger
                        .yields_with
                ));
                gave = true;
                break;
            }
        }
        assert!(gave);
        let thief = w.gangs()[g].leader;
        w.player_mut().pos = w.actor(thief).pos.offset(-1, 0);
        let offers = w.parley_offers();
        assert_eq!(offers[0].approach, Approach::TakeBack);
        assert!(offers[0].label.contains(&w.item(ring).display_name()));
        let events = w.perform(Action::Parley(Approach::TakeBack));
        assert!(said(&events, &text().bands.scavenger.gives_back));
        assert!(in_pack(&w, ring));
        assert!(w.gangs()[g].stolen.is_none());
        assert!(!w
            .parley_offers()
            .iter()
            .any(|o| o.approach == Approach::TakeBack));
        // Let go, it is gone.
        let events = w.perform(Action::Parley(Approach::Leave));
        assert!(said(
            &events,
            &w.basic_temper(&w.gangs[g].leader_name).scavenger.let_go
        ));
        assert_eq!(w.gangs()[g].standing, Standing::Routed);
        assert!(w.parley().is_none());
    }

    #[test]
    fn spoken_to_first_it_gives_up_at_once() {
        let (mut w, g, _) = prey();
        let thief = w.gangs()[g].leader;
        w.actors[thief.0 as usize].pos = at(9, 2);
        let events = w.perform(Action::Move(crate::geom::Dir8::E));
        assert!(
            said(
                &events,
                &w.basic_temper(&w.gangs[g].leader_name).scavenger.yields
            ),
            "{}",
            messages(&events)
        );
        assert_eq!(w.gangs()[g].standing, Standing::Truce);
        assert_eq!(w.player().pos, at(8, 2), "a word, not a step");
        // A blow at one who has given up is a fight, and nobody's
        // business but theirs.
        strike(&mut w, thief);
        if w.actor(thief).alive {
            assert_ne!(w.gangs()[g].standing, Standing::Unmet);
        }
        assert_eq!(w.repute(), 0);
    }

    #[test]
    fn its_traces_are_found_before_it_is() {
        let (mut w, g, _) = prey();
        let thief = w.gangs()[g].leader;
        // Beyond the light and coming on.
        for item in w.lit_carried() {
            w.items[item.0 as usize].lit = false;
        }
        w.refresh_sight();
        w.actors[thief.0 as usize].pos = at(19, 2);
        let mut events = Vec::new();
        w.scavenger_prowls(thief, g, &mut events);
        assert!(
            said(&events, &text().bands.scavenger.tell),
            "{}",
            messages(&events)
        );
        // Said once.
        let mut events = Vec::new();
        w.scavenger_prowls(thief, g, &mut events);
        assert!(!said(&events, &text().bands.scavenger.tell));
        assert!(w.actor(thief).pos.distance(w.player().pos) < 11);
    }

    #[test]
    fn five_silver_buys_something_true_about_the_field() {
        let mut w = crate::field::roll_field_for_test(7);
        w.no_wandering = true;
        let here = w.player().pos;
        let purse = w.purse();
        w.earn(1000 - purse.min(1000), &mut Vec::new());
        let spot = crate::field::free_beside(&w, here).expect("room beside the looter");
        let g = w.spawn_scavenger(spot).unwrap();
        w.refresh_sight();
        w.scavenger_yields(g, &mut Vec::new());
        let purse = w.purse();
        let known = w.camp.rumours.len();
        let events = w.perform(Action::Parley(Approach::Rumour));
        assert!(
            said(&events, &text().bands.scavenger.rumour),
            "{}",
            messages(&events)
        );
        assert_eq!(w.purse(), purse - RUMOUR_PRICE * 10);
        assert_eq!(w.camp.rumours.len(), known + 1);
        let rumour = w.camp.rumours.last().unwrap();
        assert!(rumour.truth);
        let state = crate::camp::rumoured(w.mounds()[rumour.mound].1);
        assert!(rumour.text.contains(state), "{}", rumour.text);
        assert!(messages(&events).contains(state));
        // They know one thing.
        let row = w
            .parley_offers()
            .into_iter()
            .find(|o| o.approach == Approach::Rumour)
            .unwrap();
        assert!(!row.live);
    }
}
