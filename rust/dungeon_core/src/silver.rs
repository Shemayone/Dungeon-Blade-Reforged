//! Loose coin is reckoned once, at the end of each partner's expedition.
//! Stacks stay in their field. A partner's tally travels with the contract.
use crate::camp::silver;
use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::{check, Action, Background, Difficulty, Event, ItemId, ItemKind, Skill, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    /// Number of coins already owned or counted, by field-local item id.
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

impl World {
    /// Observe the party's actual holdings on both sides of a transfer.
    /// This covers partial pours, nested bags, lifted urns and porters too.
    pub(crate) fn count_party_coins(&mut self, credit: bool) {
        let hands = self.hands_out();
        let mut items: Vec<_> = self.player().equipment.iter().flatten().copied().collect();
        let mut bags = vec![self.belt];
        bags.extend(hands.iter().filter_map(|&h| self.hire.hands[h].pack));
        for bag in bags {
            items.extend(self.container(bag).items().into_iter().map(|(i, _, _)| i));
        }
        let mut found = 0;
        while let Some(id) = items.pop() {
            if let Some(bag) = self.item(id).container {
                items.extend(self.container(bag).items().into_iter().map(|(i, _, _)| i));
            }
            if self.item(id).kind == ItemKind::Coins {
                let count = self.item(id).count;
                let seen = self.silver.counted.insert(id.0, count).unwrap_or(0);
                if count > seen {
                    found += self.item(id).value() / count * (count - seen);
                }
            }
        }
        if credit && found > 0 {
            for h in hands {
                if self.loot_shares.contains_key(&h) {
                    self.silver.partners.entry(h).or_default().found += found;
                }
            }
        }
    }

    /// Already counted coins move first. In a mixed stack the remaining
    /// unclaimed coins can still count when they actually enter the party.
    pub(crate) fn move_counted_coins(&mut self, from: ItemId, into: ItemId, moved: u32) {
        if self.item(from).kind != ItemKind::Coins {
            return;
        }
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

    pub(crate) fn silver_page(&self, h: usize, response: Option<&str>) -> Option<Dialogue> {
        let hand = self.hire.hands.get(h)?;
        if !self.at_camp() || !self.hire.sharing.contains(&h) {
            return None;
        }
        let w = words();
        let tally = self.silver.partners.get(&h)?;
        let mut page = Dialogue {
            name: hand.name.clone(),
            portrait: Portrait::Looter(tally.face),
            place: w.place.replace("{trade}", hand.trade.name()),
            line: String::new(),
            detail: w.available.replace("{funds}", &silver(self.funds())),
            replies: vec![],
        };
        if let Some(line) = response {
            page.line = line.to_owned();
            let (words, next) = match self.silver_question() {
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
        if self.silver_question() != Some(Topic::Silver(h, None)) {
            return None;
        }
        let due = self.silver_due(h);
        let price = silver(due);
        let line = if tally.caught { &w.caught } else { &w.demand };
        page.line = line
            .replace("{total}", &silver(tally.found))
            .replace("{percent}", &self.loot_shares[&h].to_string())
            .replace("{due}", &price);
        let mut reply = |words, answer, check| {
            page.replies.push(Reply {
                words,
                next: Next::Act(Action::DivideSilver(h, answer)),
                check,
            })
        };
        if due <= self.funds() {
            reply(w.pay.replace("{due}", &price), Answer::Pay, None);
        } else {
            reply(w.credit.replace("{due}", &price), Answer::Credit, None);
        }
        let offer = Self::bluff_price(due);
        if !tally.caught && offer < due && offer <= self.funds() {
            let skill = Skill::Bargain;
            let difficulty = terms().bluff;
            let c = &self.player().character;
            let mods = self.dialogue_modifiers();
            reply(
                w.bluff.replace("{offer}", &silver(offer)),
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
        Some(page)
    }

    /// Only the current speaker's displayed replies are valid. A failed
    /// bluff stays on the books even if the player saves at the demand.
    pub(crate) fn divide_silver(&mut self, h: usize, answer: Answer, events: &mut Vec<Event>) {
        let Some(page) = self.silver_page(h, None) else {
            return;
        };
        if !page
            .replies
            .iter()
            .any(|r| r.next == Next::Act(Action::DivideSilver(h, answer)))
        {
            return;
        }
        let w = words();
        let due = self.silver_due(h);
        let mut pay = due;
        let mut line = &w.paid;
        if answer == Answer::Bluff {
            let mods = self.dialogue_modifiers();
            let c = self.player().character.clone();
            let roll = check::check(&mut self.play_rng, &c, Skill::Bargain, terms().bluff, mods);
            let success = roll.success;
            events.push(Event::Check(roll));
            if !success {
                self.silver.partners.get_mut(&h).unwrap().caught = true;
                self.lose_burglar_trust();
                events.push(Event::Message(self.silver_page(h, None).unwrap().line));
                events.push(Event::Dialogue(Topic::Silver(h, None)));
                return;
            }
            pay = Self::bluff_price(due);
            line = &w.fooled;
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
                if !self.silver.partners[&h].caught {
                    self.lose_burglar_trust();
                }
                self.hire.shunned = crate::data::data().camp.hired.shunned;
                line = &w.shunned;
            }
        }
        // Keep the face for the closing reply. The sale contract is separate.
        self.silver.partners.get_mut(&h).unwrap().found = 0;
        let response = line
            .replace("{due}", &silver(pay))
            .replace("{visits}", &self.hire.shunned.to_string());
        events.push(Event::Message(format!(
            "{} — {response}",
            self.hire.hands[h].name
        )));
        events.push(Event::Dialogue(Topic::Silver(h, Some(response))));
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
        assert_eq!(w.sale_shares(200).collect::<Vec<_>>(), vec![(h, 30)]);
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
