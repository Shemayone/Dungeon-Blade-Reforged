//! Loose coin is reckoned once, at the end of each partner's expedition.
//! Stacks stay in their field. A partner's tally travels with the contract.
use crate::camp::silver;
use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::{check, Action, Background, Difficulty, Event, ItemId, ItemKind, Skill, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    /// Number of coins or valuable units already owned or counted, by field-local item id.
    pub(crate) counted: BTreeMap<u32, u32>,
    pub(crate) partners: BTreeMap<usize, Tally>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Tally {
    pub(crate) face: Option<Background>,
    found: u32,
    caught: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Answer {
    Pay,
    Bluff,
    Credit,
    Refuse,
    Give(ItemId, u32),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Terms {
    pub(crate) bluff: Difficulty,
    pub(crate) offer: u32,
    pub(crate) reputation_loss: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    place: String,
    demand: String,
    available: String,
    pay: String,
    credit: String,
    bluff: String,
    refuse: String,
    paid: String,
    fooled: String,
    caught: String,
    recorded: String,
    shunned: String,
    next: String,
    done: String,
    waiting: String,
}

fn terms() -> &'static Terms {
    &crate::data::data().camp.burglars.silver
}

fn words() -> &'static Words {
    crate::burglars::silver_words()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Division {
    Coin,
    Goods,
}

impl Division {
    fn question(self, world: &World) -> Option<Topic> {
        match self {
            Self::Coin => world.silver_question(),
            Self::Goods => world.goods_question(),
        }
    }

    fn topic(self, h: usize, response: Option<String>) -> Topic {
        match self {
            Self::Coin => Topic::Silver(h, response),
            Self::Goods => Topic::Goods(h, response),
        }
    }

    fn due(self, world: &World, h: usize) -> u32 {
        match self {
            Self::Coin => world.silver_due(h),
            Self::Goods => world.goods_due(h),
        }
    }

    fn action(self, h: usize, due: u32, answer: Answer) -> Action {
        match self {
            Self::Coin => Action::DivideSilver(h, answer),
            Self::Goods => Action::KeepFinds(h, due, answer),
        }
    }

    fn caught(self, world: &World, h: usize) -> bool {
        match self {
            Self::Coin => world.silver.partners[&h].caught,
            Self::Goods => world.goods.caught.contains(&h),
        }
    }
}

impl World {
    pub(crate) fn party_items(&self) -> Vec<ItemId> {
        let mut items: Vec<_> = self.player().equipment.iter().flatten().copied().collect();
        let packs = self
            .hire
            .hands
            .iter()
            .filter(|hand| matches!(hand.lot, crate::Lot::Out | crate::Lot::Home))
            .filter_map(|hand| hand.pack);
        for bag in std::iter::once(self.belt).chain(packs) {
            items.extend(self.container(bag).items().into_iter().map(|(i, _, _)| i));
        }
        items.extend(self.bagged_out());
        let mut at = 0;
        while at < items.len() {
            if let Some(bag) = self.item(items[at]).container {
                items.extend(self.container(bag).items().into_iter().map(|(i, _, _)| i));
            }
            at += 1;
        }
        items
    }

    /// Compare the actual party load before and after the transfer. Buying,
    /// swapping bags or opening an urn cannot turn old gear into a find.
    pub(crate) fn count_party_finds(&mut self, credit: bool) {
        let partners: Vec<_> = self
            .hands_out()
            .into_iter()
            .filter(|h| self.loot_shares.contains_key(h))
            .collect();
        let mut found = 0;
        for id in self.party_items() {
            let coin = self.item(id).kind == ItemKind::Coins;
            if !coin && !self.is_valuable(id) {
                continue;
            }
            let count = self.item(id).count;
            let seen = self.silver.counted.insert(id.0, count).unwrap_or(0);
            if credit && count > seen {
                if coin {
                    found += self.item(id).value() / count * (count - seen);
                } else {
                    self.goods.found(id, count - seen, &partners);
                }
            }
        }
        if found > 0 {
            for h in partners {
                self.silver.partners.entry(h).or_default().found += found;
            }
        }
    }

    /// Already counted units move first. This also handles a new gem
    /// added to a stack of stones the looter brought from home.
    pub(crate) fn move_counted_units(&mut self, from: ItemId, into: ItemId, moved: u32) {
        self.goods.transfer(from, into, moved);
        let counted = &mut self.silver.counted;
        if let Some(n) = counted.get_mut(&from.0) {
            let known = moved.min(*n);
            *n -= known;
            if *n == 0 {
                counted.remove(&from.0);
            }
            *counted.entry(into.0).or_default() += known;
        }
    }

    fn silver_due(&self, h: usize) -> u32 {
        let found = self.silver.partners[&h].found;
        (u64::from(found) * u64::from(self.loot_shares[&h]) / 100) as u32
    }

    pub(crate) fn retain_silver_partners(&mut self) {
        self.silver
            .partners
            .retain(|h, _| self.loot_shares.contains_key(h));
    }

    /// There is one conversation per surviving partner, in hiring order.
    pub fn silver_question(&self) -> Option<Topic> {
        if !self.at_camp() || self.over.is_some() {
            return None;
        }
        self.hire
            .sharing
            .iter()
            .copied()
            .find(|h| {
                self.silver.partners.contains_key(h)
                    && self.loot_shares.contains_key(h)
                    && self.silver_due(*h) > 0
            })
            .map(|h| Topic::Silver(h, None))
    }

    pub(crate) fn silver_block(&self) -> Option<String> {
        self.silver_question().map(|_| words().waiting.clone())
    }

    fn bluff_price(due: u32) -> u32 {
        (u64::from(due) * u64::from(terms().offer)).div_ceil(100) as u32
    }

    pub(crate) fn division_page(
        &self,
        h: usize,
        response: Option<&str>,
        kind: Division,
    ) -> Option<Dialogue> {
        let goods = kind == Division::Goods;
        let g = crate::burglars::goods_words();
        let hand = self.hire.hands.get(h)?;
        if !self.at_camp() || !self.hire.sharing.contains(&h) {
            return None;
        }
        let w = words();
        let tally = self.silver.partners.get(&h).cloned().unwrap_or_default();
        let mut page = Dialogue {
            name: hand.name.clone(),
            portrait: Portrait::Looter(tally.face),
            place: (if goods { &g.place } else { &w.place }).replace("{trade}", hand.trade.name()),
            line: String::new(),
            detail: w.available.replace("{funds}", &silver(self.funds())),
            replies: vec![],
        };
        if let Some(line) = response {
            page.line = line.to_owned();
            let (words, next) = match kind.question(self) {
                Some(topic) => (w.next.clone(), Next::Page(topic)),
                None => (w.done.clone(), Next::Leave),
            };
            page.replies.push(Reply {
                words,
                next,
                check: None,
            });
            return Some(page);
        }
        if kind.question(self) != Some(kind.topic(h, None)) {
            return None;
        }
        let due = kind.due(self, h);
        let price = silver(due);
        let caught = kind.caught(self, h);
        let (line, total) = if goods {
            let lots = self.kept_lots(h);
            let name = &lots.first()?.1;
            let what = if lots.len() == 1 { &g.one } else { &g.many };
            let line = if caught { &g.caught } else { &g.demand };
            (
                line.replace(
                    "{kept}",
                    &what
                        .replace("{item}", name)
                        .replace("{more}", &(lots.len() - 1).to_string()),
                ),
                self.kept_value(h),
            )
        } else {
            (
                if caught { &w.caught } else { &w.demand }.clone(),
                tally.found,
            )
        };
        page.line = line
            .replace("{total}", &silver(total))
            .replace("{percent}", &self.loot_shares[&h].to_string())
            .replace("{due}", &price);
        let mut reply = |words, answer, check| {
            page.replies.push(Reply {
                words,
                next: Next::Act(kind.action(h, due, answer)),
                check,
            })
        };
        if due <= self.funds() {
            reply(
                (if goods { &g.pay } else { &w.pay }).replace("{due}", &price),
                Answer::Pay,
                None,
            );
        } else {
            reply(w.credit.replace("{due}", &price), Answer::Credit, None);
        }
        let offer = Self::bluff_price(due);
        if !caught && offer < due && offer <= self.funds() {
            let skill = Skill::Bargain;
            let difficulty = terms().bluff;
            let c = &self.player().character;
            let mods = self.dialogue_modifiers();
            reply(
                (if goods { &g.bluff } else { &w.bluff }).replace("{offer}", &silver(offer)),
                Answer::Bluff,
                Some(Preview {
                    label: skill.name(),
                    skill,
                    difficulty,
                    chance: check::chance(c, skill, difficulty, &mods),
                    modifier: check::standing_modifiers(c, skill)
                        .iter()
                        .chain(&mods)
                        .map(|m| m.value)
                        .sum(),
                }),
            );
        }
        reply(w.refuse.clone(), Answer::Refuse, None);
        if goods {
            page.replies.push(Reply {
                words: g.review.clone(),
                check: None,
                next: Next::Page(Topic::Appraisal(h, 0)),
            });
            page.replies.push(Reply {
                words: g.sell.clone(),
                check: None,
                next: Next::Leave,
            });
        }
        Some(page)
    }

    /// Only the current speaker's displayed replies are valid. A failed
    /// bluff stays on the books even if the player saves at the demand.
    pub(crate) fn divide(
        &mut self,
        kind: Division,
        h: usize,
        answer: Answer,
        events: &mut Vec<Event>,
    ) {
        let page = match (kind, answer) {
            (Division::Goods, Answer::Give(id, _)) => self.offer_find(h, id),
            (_, Answer::Give(..)) => None,
            _ => self.division_page(h, None, kind),
        };
        let Some(page) = page else {
            return;
        };
        let due = kind.due(self, h);
        if !page
            .replies
            .iter()
            .any(|r| r.next == Next::Act(kind.action(h, due, answer)))
        {
            return;
        }
        if let Answer::Give(id, _) = answer {
            self.give_find(h, id, events);
            return;
        }
        let w = words();
        let goods = kind == Division::Goods;
        let g = crate::burglars::goods_words();
        let mut pay = due;
        let mut line = if goods { &g.paid } else { &w.paid };
        if answer == Answer::Bluff {
            let mods = self.dialogue_modifiers();
            let c = self.player().character.clone();
            let roll = check::check(&mut self.play_rng, &c, Skill::Bargain, terms().bluff, mods);
            let success = roll.success;
            events.push(Event::Check(roll));
            if !success {
                if goods {
                    self.goods.caught.insert(h);
                } else {
                    self.silver.partners.get_mut(&h).unwrap().caught = true;
                }
                self.lose_burglar_trust();
                events.push(Event::Message(
                    self.division_page(h, None, kind).unwrap().line,
                ));
                events.push(Event::Dialogue(kind.topic(h, None)));
                return;
            }
            pay = Self::bluff_price(due);
            line = if goods { &g.fooled } else { &w.fooled };
        }
        if matches!(answer, Answer::Pay | Answer::Bluff) {
            if !self.pay(pay, events) {
                return;
            }
            events.push(Event::Paid);
        } else {
            self.hire.owed += due;
            line = &w.recorded;
            if answer == Answer::Refuse {
                if !kind.caught(self, h) {
                    self.lose_burglar_trust();
                }
                self.hire.shunned = crate::data::data().camp.hired.shunned;
                line = &w.shunned;
            }
        }
        // Keep the face for the closing reply. The sale contract is separate.
        if goods {
            self.goods.settled.insert(h);
        } else {
            self.silver.partners.get_mut(&h).unwrap().found = 0;
        }
        let response = line
            .replace("{due}", &silver(pay))
            .replace("{visits}", &self.hire.shunned.to_string());
        events.push(Event::Message(format!(
            "{} — {response}",
            self.hire.hands[h].name
        )));
        events.push(Event::Dialogue(kind.topic(h, Some(response))));
    }

    fn lose_burglar_trust(&mut self) {
        self.repute = (self.repute - terms().reputation_loss).max(-crate::faction::REPUTE_MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::burglars::{Offer, Partner};
    use crate::{Find, Interaction, InteractionTarget, ItemDest, ItemLocation, Make, Trade};

    fn trip() -> (World, usize) {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        w.no_wandering = true;
        w.start_at_camp(30);
        w.repute = 1;
        w.player_mut().pos = w.camp_walkers()[0].pos.offset(0, 1);
        w.refresh_sight();
        let p = Partner::Walker(w.camp.visit, 0);
        w.perform(Action::BargainWith(p, Offer::JoinForShare(15)));
        let h = w.hands_out()[0];
        w.travel(&mut vec![]);
        assert!(!w.at_camp());
        (w, h)
    }

    fn coins(w: &mut World, make: Make, count: u32) -> ItemId {
        w.put(
            Find {
                make: Some(make),
                count,
                ..Find::plain(ItemKind::Coins)
            },
            ItemLocation::Ground(w.player().pos),
        )
        .unwrap()
    }

    fn take(w: &mut World, id: ItemId) {
        w.perform(Action::Interact(
            InteractionTarget::Item(id),
            Interaction::Take,
        ));
    }

    fn back() -> (World, usize) {
        let (mut w, h) = trip();
        let id = coins(&mut w, Make::Silver, 20);
        take(&mut w, id);
        w.travel(&mut vec![]);
        assert_eq!(w.silver_question(), Some(Topic::Silver(h, None)));
        (w, h)
    }

    #[test]
    fn only_new_coin_counts_even_when_split_merged_dropped_or_spent() {
        let (mut w, h) = trip();
        let purse = w.carried_coins()[0];
        w.perform(Action::MoveItem(purse, ItemDest::Ground));
        take(&mut w, purse);
        w.earn(33, &mut vec![]);
        assert_eq!(w.silver.partners[&h].found, 0);
        let id = coins(&mut w, Make::Silver, 20);
        take(&mut w, id);
        assert_eq!(w.silver.partners[&h].found, 200);
        let id = w
            .carried_coins()
            .into_iter()
            .find(|i| w.item(*i).count >= 20)
            .unwrap();
        w.perform(Action::Split(id));
        let part = *w.carried_coins().iter().max_by_key(|i| i.0).unwrap();
        w.perform(Action::MoveItem(part, ItemDest::Ground));
        take(&mut w, part);
        assert_eq!(w.silver.partners[&h].found, 200);
        assert!(w.pay(41, &mut vec![]));
        let a = coins(&mut w, Make::Copper, 5);
        let b = coins(&mut w, Make::Copper, 5);
        let p = w.player().pos;
        w.perform(Action::Interact(
            InteractionTarget::ItemsAt(p),
            Interaction::TakeAll,
        ));
        assert!(matches!(
            w.item(a).location,
            ItemLocation::Container(_) | ItemLocation::Gone
        ));
        assert!(matches!(
            w.item(b).location,
            ItemLocation::Container(_) | ItemLocation::Gone
        ));
        assert_eq!(w.silver.partners[&h].found, 210);
        assert_eq!(w.silver_due(h), 31);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        w.travel(&mut vec![]);
        let before = w.funds();
        assert_eq!(
            w.perform(Action::Wait),
            vec![Event::Dialogue(Topic::Silver(h, None))]
        );
        let answer = Action::DivideSilver(h, Answer::Pay);
        assert!(w.perform(answer).contains(&Event::Paid));
        assert!(w.perform(answer).is_empty());
        assert_eq!(w.funds(), before - 31);
        assert!(w.silver_question().is_none());
        assert_eq!(w.sale_shares(200, None).collect::<Vec<_>>(), vec![(h, 30)]);
    }

    #[test]
    fn a_bluff_can_save_half_or_cost_reputation_and_cannot_be_retried() {
        let (base, h) = back();
        let before = base.funds();
        let rep = base.repute();
        let bluff = Action::DivideSilver(h, Answer::Bluff);
        let mut outcomes = [false; 2];
        for seed in 0..100 {
            let mut w = base.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut twin = w.clone();
            let e = w.perform(bluff);
            assert_eq!(e, twin.perform(bluff));
            let success = e
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) if c.skill == Skill::Bargain => Some(c.success),
                    _ => None,
                })
                .unwrap();
            outcomes[success as usize] = true;
            let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
            assert!(w.perform(bluff).is_empty());
            if success {
                assert_eq!((w.funds(), w.repute()), (before - 15, rep));
                assert!(w.silver_question().is_none());
            } else {
                assert_eq!((w.funds(), w.repute()), (before, rep - 1));
                assert_eq!(w.silver_question(), Some(Topic::Silver(h, None)));
                assert!(w
                    .perform(Action::DivideSilver(h, Answer::Pay))
                    .contains(&Event::Paid));
                assert_eq!(w.funds(), before - 30);
            }
            if outcomes == [true, true] {
                break;
            }
        }
        assert_eq!(outcomes, [true, true]);
    }

    #[test]
    fn hiding_the_purse_cannot_cancel_the_claim_and_refusal_shuts_the_post() {
        let (mut w, h) = trip();
        let id = coins(&mut w, Make::Silver, 20);
        take(&mut w, id);
        for id in w.carried_coins() {
            w.perform(Action::MoveItem(id, ItemDest::Ground));
        }
        w.travel(&mut vec![]);
        let rep = w.repute();
        assert!(w.perform(Action::DivideSilver(h, Answer::Pay)).is_empty());
        w.perform(Action::DivideSilver(h, Answer::Credit));
        assert_eq!((w.hire.owed, w.hire.shunned, w.repute()), (30, 0, rep));
        assert!(w.hire_refusal(Trade::Torchbearer).is_some());
        w.earn(30, &mut vec![]);
        w.settle_hire(&mut vec![]);
        assert_eq!(w.hire.owed, 0);

        let (mut w, h) = back();
        assert!(w
            .perform(Action::DivideSilver(h, Answer::Credit))
            .is_empty());
        let before = w.funds();
        w.perform(Action::DivideSilver(h, Answer::Refuse));
        assert_eq!((w.funds(), w.hire.owed, w.repute()), (before, 30, rep - 1));
        w.settle_hire(&mut vec![]);
        assert_eq!(w.hire.owed, 0);
        assert!(w.hire.shunned > 0 && w.hire_refusal(Trade::Torchbearer).is_some());
    }

    #[test]
    fn a_late_partner_counts_only_later_finds_including_a_porters_pack() {
        let (mut w, h) = trip();
        let first = coins(&mut w, Make::Silver, 20);
        take(&mut w, first);
        let at = w.free_near(w.player().pos, 1).unwrap();
        let actor = w.spawn_actor(Trade::Porter.kind(), at).unwrap();
        let other = w.sign_burglar(actor, "Porter".into(), Trade::Porter, 0, &mut vec![]);
        w.loot_shares.insert(other, 20);
        let pack = w.hire.hands[other].pack.unwrap();
        let id = coins(&mut w, Make::Silver, 10);
        w.perform(Action::MoveItem(id, ItemDest::Container(pack, None)));
        assert_eq!(w.item(id).location, ItemLocation::Container(pack));
        assert_eq!(w.silver.partners[&h].found, 300);
        assert_eq!(w.silver.partners[&other].found, 100);
        w.travel(&mut vec![]);
        let before = w.funds();
        assert!(w
            .perform(Action::DivideSilver(other, Answer::Pay))
            .is_empty());
        w.perform(Action::DivideSilver(h, Answer::Pay));
        assert_eq!(w.silver_question(), Some(Topic::Silver(other, None)));
        assert_eq!(w.funds(), before - 45);
        w.perform(Action::DivideSilver(other, Answer::Pay));
        assert_eq!(w.funds(), before - 65);
        assert!(w.silver_question().is_none());
    }

    #[test]
    fn only_coins_that_fit_in_the_purse_are_divided() {
        let (mut w, h) = trip();
        let purse = w.carried_coins()[0];
        let ItemLocation::Container(c) = w.item(purse).location else {
            panic!()
        };
        let (_, x, y) = w
            .container(c)
            .items()
            .into_iter()
            .find(|(i, _, _)| *i == purse)
            .unwrap();
        let pile = coins(&mut w, Make::Silver, 100);
        let dest = ItemDest::Container(c, Some((x, y)));
        w.perform(Action::MoveItem(pile, dest));
        assert_eq!(w.item(pile).count, 30);
        assert_eq!(w.silver.partners[&h].found, 700);
        w.perform(Action::MoveItem(pile, dest));
        assert_eq!(w.silver.partners[&h].found, 700);
        take(&mut w, pile);
        assert_eq!(w.silver.partners[&h].found, 1000);
    }

    #[test]
    fn a_dead_partner_or_a_wage_hire_has_no_claim() {
        let (mut w, h) = trip();
        let mut wages = w.clone();
        wages.loot_shares.clear();
        let id = coins(&mut wages, Make::Silver, 20);
        take(&mut wages, id);
        wages.travel(&mut vec![]);
        assert!(wages.silver_question().is_none());
        let id = coins(&mut w, Make::Silver, 20);
        take(&mut w, id);
        w.hand_dies(h, &mut vec![]);
        w.travel(&mut vec![]);
        assert!(w.silver_question().is_none() && w.silver.partners.is_empty());
    }
}
