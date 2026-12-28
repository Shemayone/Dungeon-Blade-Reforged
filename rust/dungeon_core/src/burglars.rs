//! Deals with passers-by and looter crews. Only taking an offer spends
//! anything. The numbered pages and their prices are pure world queries.
use crate::camp::silver;
use crate::conversations::{Speaker, Subject};
use crate::dialogue::{Dialogue, Next, Preview, Reply, Topic};
use crate::{
    check, Action, Background, Band, Deal, Difficulty, Event, Find, GridPos, ItemCategory, ItemId,
    ItemKind, ItemLocation, RumourTier, Skill, Standing, Trade, Trader, World,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Keys in names.ron, in the order of wanderers::first_field_member.
/// A new visit refreshes their trading accounts but keeps their identities.
pub(crate) const STARTER_NAMES: [&str; 10] = [
    "cairn_wren",
    "cairn_bram",
    "cairn_edra",
    "cairn_joss",
    "cairn_merrin",
    "cairn_roan",
    "cairn_noll",
    "cairn_tilda",
    "cairn_fenn",
    "cairn_pip",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Partner {
    Walker(u32, usize), // visit and route, independent of the square
    Crew(usize),        // field-local gang
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    Trade,
    Sell(usize),
    Rumours,
    Hire,
    Share,
    Raids(usize),
    /// Whose cairn it is.
    Claim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Offer {
    Buy(ItemKind, u32),
    Sell(ItemId, u32, usize),
    Exchange(usize),
    Haggle,
    Join(u32),
    HaggleShare,
    JoinForShare(u32),
    /// Leave a cairn to the looter, for so much.
    StandAside(u32),
    StareDown,
}

impl Offer {
    fn page(self) -> Page {
        match self {
            Self::Buy(..) => Page::Trade,
            Self::Sell(_, _, start) => Page::Sell(start),
            Self::Exchange(_) => Page::Rumours,
            Self::Haggle | Self::Join(_) => Page::Hire,
            Self::HaggleShare | Self::JoinForShare(_) => Page::Share,
            Self::StandAside(_) | Self::StareDown => Page::Claim,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Account {
    bought: Vec<ItemKind>,
    sold: bool,
    swapped: bool,
    bargained: Option<bool>,
    joined: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dealings {
    pub(crate) street: BTreeMap<usize, Account>,
    crews: BTreeMap<usize, Account>,
}

impl Dealings {
    /// The routes of the passers-by who have signed on.
    pub(crate) fn recruits(&self) -> impl Iterator<Item = usize> + '_ {
        self.street
            .iter()
            .filter(|(_, a)| a.joined)
            .map(|(&route, _)| route)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    stock: [ItemKind; 3],
    buy: (u32, u32),
    sell: (u32, u32),
    purse: u32,
    bargain: (Difficulty, Difficulty),
    discount: u32,
    share: (u32, u32),
    share_reduction: u32,
    pub(crate) silver: crate::silver::Terms,
    talk_turns: u32,
}

impl Terms {
    pub(crate) fn valid(&self, hired: &crate::hire::HireData) -> bool {
        let highest = hired
            .hands
            .iter()
            .map(|h| h.share)
            .fold(self.share.0, u32::max);
        self.stock.iter().enumerate().all(|(i, k)| {
            !self.stock[..i].contains(k)
                && matches!(
                    k,
                    ItemKind::Torch | ItemKind::Bandage | ItemKind::Rations | ItemKind::OilFlask
                )
        }) && self.sell.0 > 0
            && self.sell.0 <= self.sell.1
            && self.sell.1 < self.buy.1
            && self.buy.1 <= self.buy.0
            && self.purse > 0
            && (1..100).contains(&self.discount)
            && (1..self.share.1).contains(&self.share_reduction)
            && self.share.1 <= self.share.0
            && (1..100).contains(&self.silver.offer)
            && (1..=crate::faction::REPUTE_MAX).contains(&self.silver.reputation_loss)
            && highest.saturating_mul(hired.most) < 100
            && self.talk_turns > 0
    }
}

fn terms() -> &'static Terms {
    &crate::data::data().camp.burglars
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    silver: crate::silver::Words,
    goods: crate::goods::Words,
    trade: String,
    gossip: String,
    hire: String,
    back: String,
    buy: String,
    sell: String,
    show: String,
    bid: String,
    nothing: String,
    more: String,
    return_trade: String,
    bought: String,
    sold: String,
    purse: String,
    short: String,
    repeat: String,
    tip: String,
    price: String,
    pass: String,
    spent: String,
    quiet: String,
    terms: String,
    sign: String,
    propose_share: String,
    share_terms: String,
    sign_share: String,
    bargain_share: String,
    wages: String,
    share_joined: String,
    share_home: String,
    share_paid: String,
    share_total: String,
    promised: String,
    bargain: String,
    joined: String,
    already: String,
    absent: String,
}

pub(crate) fn goods_words() -> &'static crate::goods::Words {
    &words().goods
}

pub(crate) fn silver_words() -> &'static crate::silver::Words {
    &words().silver
}

fn words() -> &'static Words {
    static BOOK: OnceLock<Words> = OnceLock::new();
    BOOK.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/burglars.ron"
        )))
        .expect("data/text/burglars.ron")
    })
}

fn reply(words: &str, next: Next) -> Reply {
    Reply {
        words: words.into(),
        next,
        check: None,
    }
}

fn priced(line: &str, price: u32) -> String {
    line.replace("{price}", &silver(price))
}

fn percent(line: &str, rate: u32) -> String {
    line.replace("{percent}", &rate.to_string())
}

pub(crate) fn share_notice(name: &str, rate: u32, paid: Option<u32>) -> String {
    let line = match paid {
        Some(amount) => priced(&words().share_paid, amount),
        None => words().share_home.clone(),
    };
    percent(&line, rate).replace("{name}", name)
}

pub fn share_total(amount: u32) -> String {
    priced(&words().share_total, amount)
}

struct Contact {
    name: String,
    friendly: bool,
    trade: Trade,
    at: GridPos,
    back: Topic,
}

impl Partner {
    pub(crate) fn invitations(self) -> [Reply; 4] {
        let t = words();
        [
            self.link(&t.trade, Page::Trade),
            self.link(&t.gossip, Page::Rumours),
            self.link(&t.hire, Page::Hire),
            self.link(crate::conversations::raid_question(), Page::Raids(0)),
        ]
    }

    /// Asking for the cairn somebody is at, if there is one to ask for.
    pub(crate) fn claim(self, question: Option<&str>) -> Option<Reply> {
        question.map(|words| self.link(words, Page::Claim))
    }

    fn link(self, label: &str, page: Page) -> Reply {
        reply(
            label,
            Next::Page(Topic::Dealings(self, page, String::new())),
        )
    }

    pub(crate) fn offer(self, label: &str, action: Offer) -> Reply {
        reply(label, Next::Act(Action::BargainWith(self, action)))
    }

    pub(crate) fn payment(self, label: &str, action: Offer, affordable: bool) -> Reply {
        if affordable {
            self.offer(label, action)
        } else {
            reply(&format!("{label}{}", words().short), Next::Unavailable)
        }
    }
}

impl World {
    pub(crate) fn walker_recruited(&self, route: usize) -> bool {
        self.walking_with_crew(route) || self.dealings.street.get(&route).is_some_and(|a| a.joined)
            // A camp visit clears the account. The roll keeps dead hands
            // even when a new looter takes over, under their full names.
            || self.cairn_regular(route).is_some_and(|name| {
                self.hire.hands.iter().any(|hand| {
                    hand.stray && hand.lot == crate::Lot::Dead && hand.name == name
                })
            })
    }

    fn account(&mut self, who: Partner) -> &mut Account {
        match who {
            Partner::Walker(_, route) => self.dealings.street.entry(route).or_default(),
            Partner::Crew(g) => self.dealings.crews.entry(g).or_default(),
        }
    }

    fn contact(&self, who: Partner) -> Option<Contact> {
        if self.death().is_some() || self.player().health.is_down() {
            return None;
        }
        match who {
            Partner::Walker(visit, route) => {
                if visit != self.camp.visit {
                    return None;
                }
                let walker = self
                    .walkers()
                    .into_iter()
                    .find(|w| w.route == route && self.beside(w.pos))?;
                let bg = walker.background;
                let trade = match bg {
                    Background::Ranger => Trade::Torchbearer,
                    Background::Mage | Background::Sorcerer | Background::Necromancer => {
                        Trade::LoreReader
                    }
                    Background::Gravedigger | Background::Barbarian => Trade::Digger,
                    Background::Thief | Background::Knight | Background::Warrior => Trade::Porter,
                };
                Some(Contact {
                    name: self.walker_name(route),
                    friendly: self.visitor(bg).0,
                    trade,
                    at: walker.pos,
                    back: Topic::Visit(Speaker::Walker(walker.pos), Subject::More),
                })
            }
            Partner::Crew(g) => {
                let gang = self.gangs.get(g)?;
                if self.talking != Some(g)
                    || self.talking_dead.is_some()
                    || gang.band != Band::Looters
                    || !matches!(gang.standing, Standing::Friends | Standing::Truce)
                {
                    return None;
                }
                self.parley()?;
                Some(Contact {
                    name: gang.leader_name.clone(),
                    friendly: gang.standing == Standing::Friends,
                    trade: Trade::Digger,
                    at: self.actor(gang.leader).pos,
                    back: Topic::Crew(g, self.basic_temper(&gang.leader_name).hail.clone()),
                })
            }
        }
    }

    pub(crate) fn cairn_regular(&self, route: usize) -> Option<&'static str> {
        // Practice fields reuse the first field's route numbers. A recruit
        // in a region keeps the name even when the party goes elsewhere.
        self.region()?;
        let member = crate::wanderers::first_field_member(route)?;
        Some(crate::text::text().term(STARTER_NAMES[member]))
    }

    pub fn walker_name(&self, route: usize) -> String {
        if let Some(name) = self.departing_name(route) {
            return name.to_owned();
        }
        if let Some(name) = self.cairn_regular(route) {
            return name.to_owned();
        }
        let mut rng = crate::rng::Rng::new(self.street_seed() ^ route as u64);
        crate::faction::pick(&mut rng, &crate::text::text().living_given)
    }

    /// What a passing looter can still spend today after visiting the tap.
    /// Crews underground and travellers on the moor keep their usual limit.
    fn trading_purse(&self, who: Partner) -> u32 {
        let spent = match who {
            Partner::Walker(_, route) if self.at_camp() => {
                crate::camp_walkers::purchases(route, self.turn())
            }
            _ => 0,
        };
        (terms().purse * 10).saturating_sub(spent)
    }

    /// Loose finds a burglar can demand, whatever the burglar's purse.
    pub(crate) fn burglar_loot(&self, id: ItemId) -> bool {
        self.burglar_goods(id, false)
    }

    fn burglar_goods(&self, id: ItemId, include_supplies: bool) -> bool {
        let Some(item) = self.items.get(id.0 as usize) else {
            return false;
        };
        let ItemLocation::Container(storage) = item.location else {
            return false;
        };
        (item.kind.category() == ItemCategory::Loot
            || include_supplies && terms().stock.contains(&item.kind))
            && !matches!(
                item.kind,
                ItemKind::Coins
                    | ItemKind::SealStone
                    | ItemKind::Testament
                    | ItemKind::Letter
                    | ItemKind::BlackJar
                    | ItemKind::OrganJar
                    | ItemKind::LiddedJar
            )
            && !item.lit
            && item.container.is_none()
            && self.carried_storages().contains(&storage)
            && !self.promised(id)
    }

    fn burglar_bids(&self, who: Partner, friendly: bool) -> Vec<(ItemId, u32)> {
        let t = terms();
        let budget = self.trading_purse(who);
        let rate = if friendly { t.sell.1 } else { t.sell.0 };
        self.carried_items()
            .into_iter()
            .filter(|&id| self.burglar_goods(id, true))
            .filter_map(|id| {
                let price = self.item(id).value() * rate / 100;
                (price > 0 && price <= budget).then_some((id, price))
            })
            .collect()
    }

    fn burglar_tip(&self) -> Option<String> {
        if let Some(r) = self.camp.rumours.last() {
            return Some(r.text.clone());
        }
        let row = crate::data::data()
            .camp
            .stock
            .iter()
            .position(|s| s.trader == Trader::Outfitter && s.item == ItemKind::Torch)?;
        Some(priced(&words().price, self.buy_price(row)?))
    }

    pub(crate) fn burglar_page(
        &self,
        who: Partner,
        page: Page,
        response: &str,
    ) -> Option<Dialogue> {
        let c = self.contact(who)?;
        let mut d = self.dialogue(&c.back)?;
        let exit = d.replies.pop()?;
        d.replies.clear();
        let account = match who {
            Partner::Walker(_, route) => self.dealings.street.get(&route),
            Partner::Crew(g) => self.dealings.crews.get(&g),
        };
        let empty = Account::default();
        let a = account.unwrap_or(&empty);
        let t = terms();
        let w = words();
        let purse = self.purse();
        d.detail = priced(&w.purse, purse);
        let own = self.deal_words(who, &c.name);
        d.line = match page {
            Page::Trade => {
                let percent = if c.friendly { t.buy.1 } else { t.buy.0 };
                for k in t.stock {
                    if a.bought.contains(&k) {
                        continue;
                    }
                    let price = (k.def().price * 10 * percent).div_ceil(100);
                    let label = priced(&w.buy, price).replace("{item}", &k.counted(1));
                    d.replies
                        .push(who.payment(&label, Offer::Buy(k, price), purse >= price));
                }
                if !a.sold {
                    d.replies.push(who.link(&w.show, Page::Sell(0)));
                }
                own.trade.clone()
            }
            Page::Sell(start) => {
                let bids = self.burglar_bids(who, c.friendly);
                if a.sold || start > bids.len() {
                    return None;
                }
                for &(id, price) in bids.iter().skip(start).take(3) {
                    let label =
                        priced(&w.sell, price).replace("{item}", &self.item(id).display_name());
                    d.replies
                        .push(who.offer(&label, Offer::Sell(id, price, start)));
                }
                if bids.len() - start > 3 {
                    d.replies.push(who.link(&w.more, Page::Sell(start + 3)));
                }
                d.replies.push(who.link(&w.return_trade, Page::Trade));
                if bids.is_empty() {
                    w.nothing.clone()
                } else {
                    priced(&w.bid, self.trading_purse(who))
                }
            }
            Page::Rumours => {
                if a.swapped {
                    w.spent.clone()
                } else if self.mounds.is_empty() {
                    w.quiet.clone()
                } else {
                    let n = self.camp.rumours.len();
                    let label = if n == 0 { &w.tip } else { &w.repeat };
                    d.replies.push(who.offer(label, Offer::Exchange(n)));
                    d.detail = self.burglar_tip()?;
                    own.gossip.clone()
                }
            }
            Page::Raids(n) => {
                d.detail.clear();
                self.raid_answer(n, &mut d.replies, |i| {
                    Next::Page(Topic::Dealings(who, Page::Raids(i), String::new()))
                })?
            }
            Page::Claim => self.claim_terms(who, c.friendly, &mut d.replies)?,
            Page::Hire | Page::Share => self.terms_for(who, &c, a, page, &mut d.replies),
        };
        if !response.is_empty() {
            d.line = response.to_owned();
        }
        if !matches!(page, Page::Sell(_)) {
            d.replies.push(reply(&w.back, Next::Page(c.back)));
        }
        d.replies.push(exit);
        Some(d)
    }

    /// How a check in the middle of a talk would go.
    pub(crate) fn deal_preview(&self, skill: Skill, difficulty: Difficulty) -> Preview {
        let character = &self.player().character;
        let mods = self.dialogue_modifiers();
        Preview {
            label: if skill == Skill::Guts {
                skill.attribute().name()
            } else {
                skill.name()
            },
            skill,
            difficulty,
            chance: check::chance(character, skill, difficulty, &mods),
            modifier: check::standing_modifiers(character, skill)
                .iter()
                .chain(&mods)
                .map(|m| m.value)
                .sum(),
        }
    }

    fn terms_for(
        &self,
        who: Partner,
        c: &Contact,
        account: &Account,
        page: Page,
        replies: &mut Vec<Reply>,
    ) -> String {
        let w = words();
        if account.joined {
            return w.already.clone();
        }
        if let Partner::Crew(g) = who {
            let leader = self.gangs[g].leader;
            let here = self.player().pos;
            if !self.actor(leader).alive
                || !self.gangs[g].members.contains(&leader)
                || c.at.level != here.level
                || here.distance(c.at) > crate::faction::HAIL + 2
            {
                return w.absent.clone();
            }
        }
        let trade = c.trade;
        if let Some(reason) = self
            .hire_refusal(trade)
            .or_else(|| self.mark_bar(Trader::Hiring, Deal::Hire(trade)))
        {
            return reason;
        }
        let t = terms();
        let won = account.bargained == Some(true);
        let (terms, sign, mut counter, alternative) = if page == Page::Share {
            let base = if c.friendly { t.share.1 } else { t.share.0 };
            let reduced = base - t.share_reduction;
            let rate = if won { reduced } else { base };
            if !self.can_promise_share(rate) {
                replies.push(who.link(&w.wages, Page::Hire));
                return w.promised.clone();
            }
            (
                percent(&w.share_terms, rate),
                who.offer(&percent(&w.sign_share, rate), Offer::JoinForShare(rate)),
                who.offer(&percent(&w.bargain_share, reduced), Offer::HaggleShare),
                who.link(&w.wages, Page::Hire),
            )
        } else {
            let base = trade.def().pay * 10;
            let reduced = (base * (100 - t.discount)).div_ceil(100);
            let price = if won { reduced } else { base };
            (
                priced(&w.terms, price).replace(
                    "{extra}",
                    &silver(price * crate::data::data().camp.hired.overnight),
                ),
                who.payment(
                    &priced(&w.sign, price),
                    Offer::Join(price),
                    self.purse() >= price,
                ),
                who.offer(&priced(&w.bargain, reduced), Offer::Haggle),
                who.link(&w.propose_share, Page::Share),
            )
        };
        replies.push(sign);
        // One negotiation per partner, even when switching between forms of pay.
        if account.bargained.is_none() {
            let difficulty = if c.friendly { t.bargain.1 } else { t.bargain.0 };
            counter.check = Some(self.deal_preview(Skill::Bargain, difficulty));
            replies.push(counter);
        }
        replies.push(alternative);
        let terms = terms.replace("{trade}", trade.name());
        // Their own word on it comes once, before any bargaining.
        if account.bargained.is_none() && page == Page::Hire {
            format!("{} {terms}", self.deal_words(who, &c.name).hire)
        } else {
            terms
        }
    }

    /// Rebuild the offer, including its quoted price, before committing.
    /// No client-provided price, inventory index or relationship is trusted.
    pub(crate) fn bargain_with(
        &mut self,
        who: Partner,
        offer: Offer,
        events: &mut Vec<Event>,
    ) -> u32 {
        let action = Next::Act(Action::BargainWith(who, offer));
        let page = self.burglar_page(who, offer.page(), "");
        let Some((mut page, c)) = page
            .filter(|d| d.replies.iter().any(|r| r.next == action))
            .zip(self.contact(who))
        else {
            events.push(Event::Blocked);
            return 0;
        };
        let w = words();
        let mut next = offer.page();
        let response = match offer {
            Offer::Buy(kind, price) => {
                if self.hand(Find::plain(kind), events).is_none() {
                    events.push(Event::Blocked);
                    return 0;
                }
                self.pay(price, events);
                self.account(who).bought.push(kind);
                events.push(Event::Paid);
                priced(&w.bought, price)
                    .replace("{name}", &c.name)
                    .replace("{item}", &kind.counted(1))
            }
            Offer::Sell(id, price, _) => {
                let name = self.item(id).display_name();
                self.destroy_item(id);
                self.earn(price, events);
                self.account(who).sold = true;
                events.push(Event::Paid);
                next = Page::Trade;
                priced(&w.sold, price)
                    .replace("{name}", &c.name)
                    .replace("{item}", &name)
            }
            Offer::Exchange(n) => {
                let tier = if c.friendly {
                    RumourTier::DiggersWord
                } else {
                    RumourTier::TavernTalk
                };
                events.push(Event::Message(
                    w.pass
                        .replace("{name}", &c.name)
                        .replace("{news}", &page.detail),
                ));
                self.rumour_from(&c.name, tier, events);
                if let Some(r) = self.camp.rumours.get(n) {
                    let line = r.text.clone();
                    self.account(who).swapped = true;
                    line
                } else {
                    w.quiet.clone()
                }
            }
            Offer::Haggle | Offer::HaggleShare => {
                let preview = page
                    .replies
                    .iter_mut()
                    .find_map(|r| r.check.take())
                    .unwrap();
                let mods = self.dialogue_modifiers();
                let character = self.player().character.clone();
                let roll = check::check(
                    &mut self.play_rng,
                    &character,
                    preview.skill,
                    preview.difficulty,
                    mods,
                );
                self.account(who).bargained = Some(roll.success);
                let own = self.deal_words(who, &c.name);
                let answer = if roll.success {
                    &own.agreed
                } else {
                    &own.refused
                };
                events.push(Event::Check(roll));
                format!(
                    "{answer} {}",
                    self.burglar_page(who, next, "").unwrap().line
                )
            }
            Offer::StandAside(_) | Offer::StareDown => {
                let Partner::Walker(_, route) = who else {
                    events.push(Event::Blocked);
                    return 0;
                };
                let mut paid = false;
                if let Offer::StandAside(price) = offer {
                    self.pay(price, events);
                    events.push(Event::Paid);
                    paid = true;
                } else {
                    let preview = page.replies.iter_mut().find_map(|r| r.check.take());
                    let preview = preview.expect("a stare is a check");
                    let mods = self.dialogue_modifiers();
                    let character = self.player().character.clone();
                    let roll = check::check(
                        &mut self.play_rng,
                        &character,
                        preview.skill,
                        preview.difficulty,
                        mods,
                    );
                    let won = roll.success;
                    events.push(Event::Check(roll));
                    if !won {
                        self.stand_their_ground(route);
                        let line = self.burglar_page(who, next, "").map(|d| d.line);
                        let line = line.unwrap_or_default();
                        events.push(Event::Dialogue(Topic::Dealings(who, next, line)));
                        return 0;
                    }
                }
                let line = self.leave_the_cairn(route, paid, events);
                format!("{}: \"{line}\"", c.name)
            }
            Offer::Join(amount) | Offer::JoinForShare(amount) => {
                let id = match who {
                    Partner::Walker(..) => {
                        let Some(id) = self.spawn_actor(c.trade.kind(), c.at) else {
                            events.push(Event::Blocked);
                            return 0;
                        };
                        id
                    }
                    Partner::Crew(g) => {
                        // The speaker changes sides in place. A surviving
                        // member takes over the crew and its original goal.
                        let id = self.gangs[g].leader;
                        self.gangs[g].members.retain(|&m| m != id);
                        if let Some(&member) = self.gang_alive(g).first() {
                            self.pass_lantern(g, member);
                        }
                        self.talking = None;
                        self.hailed = None;
                        id
                    }
                };
                self.account(who).joined = true;
                let by_share = matches!(offer, Offer::JoinForShare(_));
                let wage = if by_share { 0 } else { amount };
                let h = self.sign_burglar(id, c.name.clone(), c.trade, wage, events);
                self.crew_hire(who, id, h, events);
                let line = if by_share {
                    self.loot_shares.insert(h, amount);
                    if let crate::dialogue::Portrait::Looter(face) = page.portrait {
                        self.silver.partners.entry(h).or_default().face = face;
                    }
                    percent(&w.share_joined, amount)
                } else {
                    w.joined.clone()
                };
                line.replace("{name}", &c.name)
                    .replace("{trade}", c.trade.name())
            }
        };
        if !matches!(offer, Offer::Exchange(_)) {
            events.push(Event::Message(response.clone()));
        }
        let parted = matches!(
            offer,
            Offer::Join(_) | Offer::JoinForShare(_) | Offer::StandAside(_) | Offer::StareDown
        );
        if !parted {
            events.push(Event::Dialogue(Topic::Dealings(who, next, response)));
        }
        match who {
            Partner::Walker(..) => 0,
            Partner::Crew(_) => self.talked(self.player().pos, terms().talk_turns, events),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActorId, Lot, Order};

    fn street() -> (World, Partner) {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        let p = stand(&mut w);
        (w, p)
    }

    fn stand(w: &mut World) -> Partner {
        w.start_at_camp(30);
        w.no_wandering = true;
        let pos = w.camp_walkers()[0].pos;
        w.player_mut().pos = pos.offset(0, 1);
        w.refresh_sight();
        let p = Partner::Walker(w.camp.visit, 0);
        assert!(w.contact(p).is_some());
        p
    }

    fn crew(standing: Standing) -> (World, usize) {
        let rows = [
            "############",
            "#..........#",
            "#.@........#",
            "#..........#",
            "############",
        ];
        let mut w = World::from_rows(&rows, Background::Thief, 5);
        w.no_wandering = true;
        let g = w.spawn_gang(GridPos::new(1, 5, 2), 3).unwrap();
        w.gangs[g].goal = None;
        w.gangs[g].standing = standing;
        w.talking = Some(g);
        w.earn(300, &mut Vec::new());
        w.refresh_sight();
        (w, g)
    }

    fn actions(w: &World, p: Partner, page: Page) -> Vec<Offer> {
        w.burglar_page(p, page, "")
            .unwrap()
            .replies
            .into_iter()
            .filter_map(|r| match r.next {
                Next::Act(Action::BargainWith(who, offer)) if who == p => Some(offer),
                _ => None,
            })
            .collect()
    }

    fn blocked(w: &mut World, p: Partner, o: Offer) {
        let before = (w.turn(), w.purse(), w.play_rng.clone(), w.dealings.clone());
        assert!(w
            .perform(Action::BargainWith(p, o))
            .contains(&Event::Blocked));
        assert_eq!(
            before,
            (w.turn(), w.purse(), w.play_rng.clone(), w.dealings.clone())
        );
    }

    #[test]
    fn asking_for_raid_news_never_spends_a_rumour_or_a_parley_offer() {
        let (w, g) = crew(Standing::Friends);
        for (mut w, p) in [street(), (w, Partner::Crew(g))] {
            w.raids.stories.extend(["First.".into(), "Last.".into()]);
            let back = w.contact(p).unwrap().back;
            let before = w.clone();
            let greeting = w.dialogue(&back).unwrap();
            let n = greeting.replies.len();
            assert!(n <= 8);
            assert_eq!(greeting.replies[n - 3].next, p.link("", Page::Hire).next);
            let Next::Page(first) = &greeting.replies[n - 2].next else {
                panic!()
            };
            let latest = w.dialogue(first).unwrap();
            assert_eq!(latest.line, "Last.");
            let Next::Page(next) = &latest.replies[0].next else {
                panic!()
            };
            let older = w.dialogue(next).unwrap();
            assert_eq!(older.line, "First.");
            assert_eq!(older.replies[0].next, Next::Page(first.clone()));
            assert_eq!(older.replies[1].next, Next::Page(back));
            assert_eq!(older.replies[2].next, greeting.replies[n - 1].next);
            assert_eq!(w, before);
            if let Partner::Crew(g) = p {
                w.gangs[g].standing = Standing::Foes;
            } else {
                w.camp.visit += 1;
            }
            assert!(w.dialogue(first).is_none());
        }
    }

    #[test]
    fn cairn_regulars_keep_distinct_names_and_faces_across_visits() {
        use crate::camp_walkers::class_of;
        use crate::wanderers::first_field_member;

        let bg = Background::Thief;
        let w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        let trail = w.walkers()[0];
        let mut again: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        again.camp.visit += 1;
        again.time += (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS) * crate::schedule::TURN;
        again.refresh_sight();
        let next = again.walkers()[0];
        assert_ne!(trail.route, next.route);
        assert_eq!(first_field_member(trail.route), Some(0));
        let mut names = std::collections::BTreeSet::new();
        for lane in 0..0x1000 {
            let route = trail.route + lane;
            if first_field_member(route).is_none() {
                continue;
            }
            let later = next.route + lane;
            let name = w.walker_name(route);
            assert!(!name.is_empty() && names.insert(name.clone()));
            assert_eq!(again.walker_name(later), name);
            assert_eq!(class_of(later), class_of(route));
            let face = w.look_of(&name, Some(class_of(route)));
            assert_eq!(again.look_of(&name, Some(class_of(later))), face);
        }
        assert_eq!(names.len(), STARTER_NAMES.len());
        // A dead crew leader or ordinary passer-by must never stand in for
        // a regular on the hiring roll. Cover both forms of living_name.
        let text = crate::text::text();
        for given in &text.living_given {
            assert!(!names.contains(given));
            for by in &text.living_bynames {
                assert!(!names.contains(by) && !names.contains(&format!("{given} {by}")));
            }
        }
        assert!(w.cairn_regular(0).is_none());
        assert!(w.cairn_regular(trail.route + 0x1000).is_none());
    }

    #[test]
    fn a_moor_burglar_can_talk_trade_and_join_only_once() {
        use crate::{Interaction, InteractionTarget};

        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        let walker = w.walkers()[0];
        let name = w.walker_name(walker.route);
        assert!(w.walker_description(walker).contains(&name));
        let partner = Partner::Walker(w.camp.visit, walker.route);
        let talk = (InteractionTarget::Walker(walker.pos), Interaction::Talk);
        assert!(!w.interactions_at(walker.pos).contains(&talk));
        w.player_mut().pos = walker.pos.offset(0, 1);
        w.refresh_sight();
        w.earn(1000, &mut Vec::new());
        let before = (w.turn(), w.play_rng.clone());
        assert!(w.interactions_at(walker.pos).contains(&talk));
        let greeting = w
            .interact(talk.0, talk.1)
            .into_iter()
            .find_map(|e| match e {
                Event::Dialogue(t @ Topic::Visit(Speaker::Walker(_), _)) => w.dialogue(&t),
                _ => None,
            })
            .unwrap();
        assert_eq!(greeting.name, name);
        assert!(greeting.portrait == crate::dialogue::Portrait::Looter(Some(walker.background)));
        for invitation in partner.invitations() {
            assert!(greeting.replies.iter().any(|r| r.next == invitation.next));
        }
        let buy = actions(&w, partner, Page::Trade)[0];
        assert_eq!(before, (w.turn(), w.play_rng.clone()));
        let Offer::Buy(_, price) = buy else { panic!() };
        let purse = w.purse();
        w.perform(Action::BargainWith(partner, buy));
        assert_eq!(w.purse(), purse - price);
        blocked(&mut w, partner, buy);
        let join = actions(&w, partner, Page::Hire)
            .into_iter()
            .find(|o| matches!(o, Offer::Join(_)))
            .unwrap();
        let here = w.player().pos;
        w.player_mut().pos = w.camp.trailhead.unwrap();
        w.refresh_sight();
        blocked(&mut w, partner, join);
        w.player_mut().pos = here;
        w.refresh_sight();
        let next_visit = Partner::Walker(w.camp.visit + 1, walker.route);
        blocked(&mut w, next_visit, join);
        w.perform(Action::BargainWith(partner, join));
        assert_eq!(w.actor_at(walker.pos), w.hire.hands[w.hands_out()[0]].actor);
        assert_eq!(w.hire.hands[w.hands_out()[0]].name, name);
        assert!(!w.walkers().iter().any(|a| a.route == walker.route));
        assert_eq!(before.0, w.turn());
        blocked(&mut w, partner, join);
    }

    #[test]
    fn a_fallen_regular_stays_dead_when_the_next_visit_clears_the_accounts() {
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        let walker = w.walkers()[0];
        let partner = Partner::Walker(w.camp.visit, walker.route);
        w.player_mut().pos = walker.pos.offset(0, 1);
        w.refresh_sight();
        w.earn(1000, &mut Vec::new());
        let join = actions(&w, partner, Page::Hire)
            .into_iter()
            .find(|o| matches!(o, Offer::Join(_)))
            .unwrap();
        w.perform(Action::BargainWith(partner, join));
        let h = w.hands_out()[0];
        let mut alive = w.clone();
        w.hand_dies(h, &mut Vec::new());
        let mut loaded: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        for game in [&mut alive, &mut loaded] {
            game.player_mut().pos = game.camp.gate.unwrap();
            game.arrive_at_camp(0, &mut Vec::new());
            assert!(game.dealings.street.is_empty());
            game.player_mut().pos = game.camp.trailhead.unwrap();
            game.arrive_in_field(0, &mut Vec::new());
        }
        let next = alive.walkers()[0].route;
        assert_ne!(walker.route, next);
        assert_eq!(alive.walker_name(next), w.hire.hands[h].name);
        assert!(loaded.walker_recruited(next));
        assert!(!loaded.walkers().iter().any(|a| a.route == next));
    }

    #[test]
    fn a_beer_at_the_counter_comes_out_of_the_customers_trading_silver() {
        let (mut w, _) = street();
        let purse = w.purse();
        let budget = terms().purse * 10;
        w.skip(100, &mut Vec::new());
        for (activity, fare) in [
            (crate::camp_walkers::Activity::Mug, crate::camp::Fare::Mug),
            (
                crate::camp_walkers::Activity::BeerSkin,
                crate::camp::Fare::Beer,
            ),
        ] {
            let customer = w
                .camp_walkers()
                .into_iter()
                .find(|c| c.activity == activity)
                .unwrap();
            let who = Partner::Walker(w.camp.visit, customer.route);
            let left = budget - crate::data::data().camp.fare[fare as usize].tenths;
            assert_eq!(w.trading_purse(who), left);
            assert!(w
                .burglar_bids(who, true)
                .iter()
                .all(|(_, price)| *price <= left));
        }
        assert_eq!(w.purse(), purse);
        assert_eq!(w.trading_purse(Partner::Crew(0)), budget);
    }

    #[test]
    fn a_demand_can_reach_valuable_loot_but_never_supplies_or_stored_goods() {
        let (mut w, p) = street();
        let bids = w.burglar_bids(p, true);
        assert!(bids
            .iter()
            .any(|&(id, _)| terms().stock.contains(&w.item(id).kind)));
        assert!(w.carried_items().iter().all(|&id| !w.burglar_loot(id)));
        assert!(!w.burglar_loot(ItemId(u32::MAX)));
        let bottle = w
            .hand(Find::plain(ItemKind::PerfumeBottle), &mut vec![])
            .unwrap();
        assert!(w.burglar_loot(bottle));
        assert!(!w.burglar_bids(p, true).iter().any(|r| r.0 == bottle));
        let chest = w.new_container(Some((4, 4))).unwrap();
        assert!(w.move_to_container(bottle, chest, None));
        assert!(!w.burglar_loot(bottle));
    }

    #[test]
    fn a_burglar_cannot_buy_the_last_mask_on_a_stale_quote() {
        let (mut w, p) = street();
        w.region = Some(crate::region::Region::new(7));
        // Even a copper mask normally exceeds a walker's purse. Simulate
        // wear so that the test exercises the reservation, not the price cap.
        let mask = Find::plain(ItemKind::BurialMask);
        let first = w.hand(mask, &mut vec![]).unwrap();
        let spare = w.hand(mask, &mut vec![]).unwrap();
        for id in [first, spare] {
            w.items[id.0 as usize].quality = Some(crate::Quality {
                material: crate::Material::Iron,
                condition: crate::Condition::Rusted,
            });
        }
        w.story_settle(&mut vec![]);
        assert!(!w.burglar_loot(first));
        assert!(w.burglar_loot(spare));
        assert!(!w.burglar_bids(p, false).iter().any(|r| r.0 == first));
        let quote = (0..w.burglar_bids(p, false).len())
            .step_by(3)
            .flat_map(|i| actions(&w, p, Page::Sell(i)))
            .find(|o| matches!(o, Offer::Sell(id, ..) if *id == spare))
            .unwrap();
        w.drop_item(first);
        assert!(w.promised(spare));
        assert!(!w.burglar_loot(spare));
        blocked(&mut w, p, quote);
        assert!(w.carried_items().contains(&spare));
    }

    #[test]
    fn stock_and_bids_move_real_goods_once_and_ignore_the_bank() {
        let (mut w, p) = street();
        let before = (w.purse(), w.turn(), w.play_rng.clone());
        let offers = actions(&w, p, Page::Trade);
        assert_eq!(offers.len(), 3);
        assert_eq!(before, (w.purse(), w.turn(), w.play_rng.clone()));
        let Offer::Buy(k, price) = offers[0] else {
            panic!()
        };
        blocked(&mut w, p, Offer::Buy(k, 1));
        let mut poor = w.clone();
        poor.pay(poor.purse(), &mut Vec::new());
        poor.camp.banked = 1000;
        blocked(&mut poor, p, offers[0]);
        blocked(&mut poor, p, Offer::Join(50));
        let before_items = w.carried_items();
        w.perform(Action::BargainWith(p, offers[0]));
        assert_eq!(w.purse(), before.0 - price);
        let id = w
            .carried_items()
            .into_iter()
            .find(|i| !before_items.contains(i) && w.item(*i).kind == k)
            .unwrap();
        blocked(&mut w, p, offers[0]);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        w.refresh_sight();
        blocked(&mut w, p, offers[0]);
        let (sale, bid) = (0..w.burglar_bids(p, false).len())
            .step_by(3)
            .flat_map(|i| actions(&w, p, Page::Sell(i)))
            .find_map(|o| match o {
                Offer::Sell(i, bid, _) if i == id => Some((o, bid)),
                _ => None,
            })
            .unwrap();
        assert!(bid < price);
        w.perform(Action::BargainWith(p, sale));
        assert!(!w.carried_items().contains(&id));
        assert_eq!(w.purse(), before.0 - price + bid);
        blocked(&mut w, p, sale);
        w.player_mut().pos = w.player().pos.offset(10, 0);
        blocked(&mut w, p, offers[1]);
    }

    #[test]
    fn exchanging_a_lead_keeps_the_old_word_and_records_the_new_one() {
        let bg = Background::Thief;
        let mut w = World::new_game(7, "Ansa", bg.character(), Some(bg));
        let p = stand(&mut w);
        let n = w.camp.rumours.len();
        let offer = Offer::Exchange(n);
        assert!(w
            .burglar_page(p, Page::Rumours, "")
            .unwrap()
            .detail
            .contains("torch"));
        let mut twin = w.clone();
        let action = Action::BargainWith(p, offer);
        assert_eq!(w.perform(action), twin.perform(action));
        assert_eq!(w.camp.rumours.len(), n + 1);
        let first = w.camp.rumours[n].clone();
        assert_eq!(first, twin.camp.rumours[n]);
        blocked(&mut w, p, Offer::Exchange(n + 1));
        let walker = w.camp_walkers()[1];
        w.player_mut().pos = walker.pos.offset(-1, 0);
        w.refresh_sight();
        let second = Partner::Walker(w.camp.visit, walker.route);
        assert_eq!(
            w.burglar_page(second, Page::Rumours, "").unwrap().detail,
            first.text
        );
        w.perform(Action::BargainWith(second, Offer::Exchange(n + 1)));
        assert_eq!(w.camp.rumours[n], first);
        assert_eq!(w.camp.rumours.len(), n + 2);
    }

    #[test]
    fn a_single_bargain_leaves_a_firm_wage_and_a_real_hand_until_home() {
        let (base, p) = street();
        for success in [true, false] {
            let mut w = base.clone();
            for seed in 0..1000 {
                w.play_rng = crate::rng::Rng::new(seed);
                let mut twin = w.clone();
                let action = Action::BargainWith(p, Offer::Haggle);
                let e = twin.perform(action);
                if e.iter().any(|e| matches!(e,Event::Check(c) if c.success == success && c.skill == Skill::Bargain)) {
                    assert_eq!(w.perform(action),e);
                    break;
                }
            }
            assert_eq!(w.purse(), base.purse());
            blocked(&mut w, p, Offer::Haggle);
            let wage = if success { 38 } else { 50 };
            let join = Offer::Join(wage);
            assert_eq!(actions(&w, p, Page::Hire), [join]);
            let old = w.contact(p).unwrap();
            w.perform(Action::BargainWith(p, join));
            let h = w.hands_out()[0];
            let actor = w.hire.hands[h].actor.unwrap();
            assert_eq!(w.actor(actor).name, old.name);
            assert_eq!(w.actor(actor).pos, old.at);
            assert_eq!(w.hire.hands[h].trade, Trade::Torchbearer);
            assert_eq!(w.purse(), base.purse() - wage);
            assert!(w.camp_walkers().iter().all(|w| w.route != 0));
            blocked(&mut w, p, join);
            w.travel(&mut Vec::new());
            assert!(!w.at_camp());
            assert_eq!(w.actor(actor).pos.level, w.player().pos.level);
            w.perform(Action::Order(h as u8, Order::Wait));
            assert_eq!(w.hire.hands[h].order, Order::Wait);
            w.travel(&mut Vec::new());
            assert_eq!(w.hire.hands[h].lot, Lot::Gone);
            assert!(w.dealings.street.is_empty());
            blocked(&mut w, p, join);
        }
    }

    #[test]
    fn a_share_can_be_signed_with_empty_pockets_and_bargained_only_once() {
        let (mut base, p) = street();
        base.pay(base.purse(), &mut Vec::new());
        let Offer::JoinForShare(asked) = actions(&base, p, Page::Share)[0] else {
            panic!()
        };
        assert!(base
            .burglar_page(p, Page::Hire, "")
            .unwrap()
            .replies
            .iter()
            .any(|r| matches!(r.next, Next::Page(Topic::Dealings(_, Page::Share, _)))));
        blocked(&mut base, p, Offer::JoinForShare(0));
        blocked(&mut base, p, Offer::Join(0));
        let mut outcomes = [false; 2];
        for seed in 0..100 {
            let mut w = base.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut twin = w.clone();
            let action = Action::BargainWith(p, Offer::HaggleShare);
            let e = w.perform(action);
            assert_eq!(e, twin.perform(action));
            let result = e
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) if c.skill == Skill::Bargain => Some(c.success),
                    _ => None,
                })
                .unwrap();
            let rate = if result { asked - 5 } else { asked };
            outcomes[result as usize] = true;
            let join = Offer::JoinForShare(rate);
            assert_eq!(actions(&w, p, Page::Share), [join]);
            blocked(&mut w, p, Offer::HaggleShare);
            blocked(&mut w, p, Offer::Haggle);
            if result {
                blocked(&mut w, p, Offer::JoinForShare(asked));
            }
            let signed = w.perform(Action::BargainWith(p, join));
            assert!(!signed.contains(&Event::Paid));
            assert_eq!(w.funds(), 0);
            let h = w.hands_out()[0];
            assert_eq!(w.hire.hands[h].wage, 0);
            assert_eq!(w.loot_shares[&h], rate);
            assert!(w.sale_shares(1000, None).next().is_none());
            blocked(&mut w, p, join);
            if outcomes == [true, true] {
                break;
            }
        }
        assert_eq!(outcomes, [true, true]);
    }

    #[test]
    fn a_crew_quotes_by_standing_and_cannot_take_a_second_roll_or_a_stale_offer() {
        for (standing, rate) in [(Standing::Truce, 20), (Standing::Friends, 15)] {
            let (mut w, g) = crew(standing);
            let p = Partner::Crew(g);
            let first = Offer::JoinForShare(rate);
            assert_eq!(actions(&w, p, Page::Share), [first, Offer::HaggleShare]);
            let mut refused = w.clone();
            refused.gangs[g].standing = Standing::Foes;
            blocked(&mut refused, p, first);
            refused.gangs[g].standing = standing;
            refused.hire.owed = 1;
            blocked(&mut refused, p, first);
            w.perform(Action::BargainWith(p, Offer::Haggle));
            blocked(&mut w, p, Offer::HaggleShare);
            let leader = w.gangs[g].leader;
            let purse = w.purse();
            let offer = actions(&w, p, Page::Share)[0];
            w.perform(Action::BargainWith(p, offer));
            let h = w.hand_of(leader).unwrap();
            assert_eq!(w.purse(), purse);
            assert_eq!(offer, Offer::JoinForShare(w.loot_shares[&h]));
            assert_eq!(w.gang_of(leader), None);
            w.hand_dies(h, &mut Vec::new());
            w.hired_travel(true, &w.company_voices(), &mut Vec::new());
            assert!(w.sale_shares(1000, None).next().is_none());
            assert!(w.loot_shares.is_empty());
        }
    }

    #[test]
    fn peaceful_crews_trade_and_the_speaker_changes_sides_in_place() {
        for standing in [Standing::Truce, Standing::Friends] {
            let (mut w, g) = crew(standing);
            let p = Partner::Crew(g);
            let leader = w.gangs[g].leader;
            let name = w.gangs[g].leader_name.clone();
            let turn = w.turn();
            let buy = actions(&w, p, Page::Trade)[0];
            w.perform(Action::BargainWith(p, buy));
            assert!(w.turn() > turn);
            blocked(&mut w, p, buy);
            let count = w.actors().count();
            let join = actions(&w, p, Page::Hire)[0];
            w.perform(Action::BargainWith(p, join));
            assert_eq!(w.actors().count(), count);
            assert!(w.parley().is_none());
            assert_ne!(w.gangs[g].leader, leader);
            assert!(w.gang_of(leader).is_none());
            assert_eq!(w.actor(leader).kind, crate::ActorKind::Digger);
            assert_eq!(w.hire.hands[w.hand_of(leader).unwrap()].name, name);
            w.talking = Some(g);
            assert!(actions(&w, p, Page::Hire).is_empty());
            blocked(&mut w, p, join);
        }
    }

    #[test]
    fn unfinished_parleys_non_looters_and_stale_or_barred_offers_cannot_sign() {
        let (mut w, g) = crew(Standing::Truce);
        let p = Partner::Crew(g);
        let hire = actions(&w, p, Page::Hire)[0];
        let buy = actions(&w, p, Page::Trade)[0];
        for s in [
            Standing::Unmet,
            Standing::Parley,
            Standing::Routed,
            Standing::Foes,
        ] {
            w.gangs[g].standing = s;
            assert!(w.burglar_page(p, Page::Trade, "").is_none());
            blocked(&mut w, p, buy);
            blocked(&mut w, p, hire);
        }
        w.gangs[g].standing = Standing::Friends;
        w.gangs[g].band = Band::Cult;
        blocked(&mut w, p, hire);
        w.gangs[g].band = Band::Looters;
        w.hire.owed = 20;
        blocked(&mut w, p, hire);
        w.hire.owed = 0;
        w.talking = None;
        blocked(&mut w, p, hire);
        w.talking = Some(g);
        w.talking_dead = Some(ActorId::PLAYER);
        blocked(&mut w, p, hire);
    }
}
