//! Trading over the counter: the goods a trader lays out, a basket of
//! what the looter would buy and sell, its running total at this visit's
//! haggled prices, and striking the whole of it at once.

use crate::camp::{Deal, Offer, Trader};
use crate::entity::{Item, ItemId};
use crate::world::{Event, World};
use crate::Action;

/// One thing a trader lays on the counter: the offer and the item as it
/// would be handed over, for drawing.
#[derive(Debug, Clone)]
pub struct Ware {
    pub offer: Offer,
    pub item: Item,
}

/// What a basket comes to, in tenths of silver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reckoning {
    /// What the goods to be bought cost.
    pub buying: u32,
    /// What the things to be sold fetch.
    pub selling: u32,
    /// What will be handed to partners out of those sales.
    pub shares: u32,
    /// Whether the looter's purse and what they sell cover it.
    pub covered: bool,
}

impl Reckoning {
    /// Silver that changes hands: positive when the looter pays.
    pub fn net(&self) -> i64 {
        self.buying as i64 + self.shares as i64 - self.selling as i64
    }
}

impl World {
    /// Whether this trader deals in goods over a counter (rather than
    /// only in services and talk).
    pub fn trades_goods(&self, trader: Trader) -> bool {
        trader.haggles() || !self.wares(trader).is_empty()
    }

    /// What the trader lays out: their stock for this camp and what was
    /// sold to them this visit, at today's prices.
    pub fn wares(&self, trader: Trader) -> Vec<Ware> {
        let stock = &crate::data::data().camp.stock;
        self.offers(trader)
            .into_iter()
            .filter_map(|offer| {
                let item = match offer.deal {
                    Deal::Buy(row) => {
                        let find = Self::stock_find(&stock[row as usize]);
                        let mut item = Item::blank(find.kind);
                        item.quality = find.quality;
                        item.make = find.make;
                        item.count = find.count;
                        item
                    }
                    Deal::BuyBack(_, id) => self.item(id).clone(),
                    _ => return None,
                };
                Some(Ware { offer, item })
            })
            .collect()
    }

    /// How the Bargain check went with this trader this visit: what the
    /// prices are moved by, in the hundred (for the fence and the roadside
    /// buyers, what they pay). `None` before it is rolled, or with those who do
    /// not haggle.
    pub fn bargain_struck(&self, trader: Trader) -> Option<i32> {
        (trader.haggles() && self.camp.haggled.iter().any(|(t, _)| *t == trader))
            .then(|| self.haggle(trader))
    }

    /// What a basket comes to at today's prices. Goods no longer on the
    /// counter and things no longer carried or not bought count nothing.
    pub fn reckon(&self, trader: Trader, buys: &[Deal], sells: &[ItemId]) -> Reckoning {
        let offers = self.offers(trader);
        let buying = buys
            .iter()
            .filter_map(|d| offers.iter().find(|o| o.deal == *d)?.price)
            .sum();
        let mut selling = 0;
        let mut shares = 0;
        let mut counts = std::collections::HashMap::new();
        for &id in sells {
            let count = counts.entry(self.item(id).kind).or_insert(0);
            if let Some((price, _)) = self.bid_after(trader, id, *count) {
                selling += price;
                *count += 1;
                if trader.splits_proceeds() {
                    shares += self
                        .sale_shares(price, Some(id))
                        .map(|(_, cut)| cut)
                        .sum::<u32>();
                }
            }
        }
        Reckoning {
            buying,
            selling,
            shares,
            covered: buying <= self.funds() + (selling - shares),
        }
    }

    /// Strikes the whole basket: everything to be sold first, so that its
    /// silver pays for the rest, then the goods in the order chosen. A
    /// purchase that cannot be paid for stops the buying there.
    pub fn strike_basket(&mut self, trader: Trader, buys: &[Deal], sells: &[ItemId]) -> Vec<Event> {
        let mut events = Vec::new();
        for id in sells {
            if self.bid(trader, *id).is_some() {
                events.extend(self.perform(Action::Deal(Deal::Sell(trader, *id))));
            }
        }
        for deal in buys {
            let done = self.perform(Action::Deal(*deal));
            let paid = done.iter().any(|e| matches!(e, Event::Paid));
            events.extend(done);
            if !paid {
                break;
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::entity::{ItemKind, Make, StructureKind};
    use crate::loot::Find;

    fn beside(w: &mut World, trader: Trader) {
        let (_, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(trader))
            .expect("everyone is on the map");
        let at = st.pos;
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
    }

    #[test]
    fn a_basket_sells_first_and_buys_with_what_it_fetched() {
        let mut w = World::new_practice(7, "Ansa", Background::Thief.character(), None);
        w.start_at_camp(0);
        beside(&mut w, Trader::Smith);
        w.camp.haggled.push((Trader::Smith, 0));
        assert_eq!(w.bargain_struck(Trader::Smith), Some(0));
        assert_eq!(w.bargain_struck(Trader::Outfitter), None);
        // A silver-hilted sword to sell, and no coin.
        let sword = w
            .hand(
                Find {
                    make: Some(Make::Silver),
                    ..Find::plain(ItemKind::Sword)
                },
                &mut Vec::new(),
            )
            .expect("a sword");
        for id in w.carried_coins() {
            w.destroy_item(id);
        }
        assert_eq!(w.funds(), 0);
        let fetches = w.bid(Trader::Smith, sword).expect("the smith buys arms").0;
        let wares = w.wares(Trader::Smith);
        assert!(!wares.is_empty() && wares.iter().all(|w| w.offer.price.is_some()));
        // The cheapest thing on the counter that the sword pays for.
        let cheap = wares
            .iter()
            .filter(|ware| ware.offer.price.unwrap() <= fetches)
            .min_by_key(|ware| ware.offer.price)
            .expect("something the sword pays for");
        let (deal, price, kind) = (
            cheap.offer.deal,
            cheap.offer.price.unwrap(),
            cheap.item.kind,
        );
        assert!(!cheap.offer.live, "not without selling first");
        let r = w.reckon(Trader::Smith, &[deal], &[sword]);
        assert_eq!((r.buying, r.selling), (price, fetches));
        assert!(r.covered);
        assert!(
            !w.reckon(
                Trader::Smith,
                &[deal, deal, deal, deal, deal, deal, deal, deal, deal, deal],
                &[]
            )
            .covered
        );
        let before = w
            .carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == kind)
            .count();
        let events = w.strike_basket(Trader::Smith, &[deal], &[sword]);
        assert!(events.iter().any(|e| matches!(e, Event::Paid)));
        assert!(!w.carried_items().contains(&sword));
        let after = w
            .carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == kind)
            .count();
        assert_eq!(after, before + 1, "bought");
        assert_eq!(w.funds(), fetches - price);
        // What was sold lies on the counter to be bought back.
        assert!(w
            .wares(Trader::Smith)
            .iter()
            .any(|ware| ware.offer.deal == Deal::BuyBack(Trader::Smith, sword)));
    }
}
