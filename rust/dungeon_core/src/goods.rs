//! Goods kept at the end of a camp visit. Mark only units first taken with
//! a partner, and keep marks on the actual items through storage and sales.
use crate::camp::silver;
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{ItemCategory, ItemId, ItemKind, ItemLocation, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goods {
    lots: BTreeMap<u32, Vec<Portion>>,
    pub(crate) settled: BTreeSet<usize>,
    pub(crate) caught: BTreeSet<usize>,
    /// A piece paid to one hand still counts towards the others' shares.
    given: BTreeSet<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Portion {
    count: u32,
    partners: Vec<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    pub place: String,
    pub demand: String,
    pub pay: String,
    pub paid: String,
    pub bluff: String,
    pub fooled: String,
    pub caught: String,
    pub sell: String,
    pub review: String,
    pub wait: String,
    list: String,
    choose: String,
    confirm: String,
    give: String,
    passed: String,
    taken: String,
    cancel: String,
    entry: String,
    more: String,
    back: String,
    pub one: String,
    pub many: String,
}

impl Goods {
    pub(crate) fn found(&mut self, id: ItemId, count: u32, partners: &[usize]) {
        if count > 0 && !partners.is_empty() {
            self.lots.entry(id.0).or_default().push(Portion {
                count,
                partners: partners.to_vec(),
            });
        }
    }

    /// The marked part of a mixed stack goes first, in a fixed order.
    pub(crate) fn transfer(&mut self, from: ItemId, into: ItemId, mut count: u32) {
        let Some(mut lots) = self.lots.remove(&from.0) else {
            return;
        };
        while count > 0 {
            let Some(mut part) = lots.pop() else { break };
            if part.count > count {
                lots.push(Portion {
                    count: part.count - count,
                    partners: part.partners.clone(),
                });
                part.count = count;
            }
            count -= part.count;
            self.lots.entry(into.0).or_default().push(part);
        }
        if !lots.is_empty() {
            self.lots.insert(from.0, lots);
        }
    }

    pub(crate) fn sold(&mut self, id: ItemId) {
        self.lots.remove(&id.0);
    }

    fn units(&self, id: ItemId, h: usize) -> u32 {
        self.lots
            .get(&id.0)
            .into_iter()
            .flatten()
            .filter(|part| part.partners.contains(&h))
            .map(|part| part.count)
            .sum()
    }
}

impl World {
    /// Ordinary tools and supplies are personal kit. Story deliveries and
    /// sealed messages cannot be held hostage by a partner's claim.
    pub(crate) fn is_valuable(&self, id: ItemId) -> bool {
        let item = self.item(id);
        (item.kind.category() == ItemCategory::Loot || item.notable)
            && !matches!(
                item.kind,
                ItemKind::Coins | ItemKind::Letter | ItemKind::Testament | ItemKind::SealStone
            )
            && item.errand.is_none()
            && !self.promised(id)
    }

    /// Freeze the set carried home before any porter puts the load down.
    /// Stowing it in a chest in camp afterwards does not cancel the share.
    pub(crate) fn bring_goods_home(&mut self) {
        if self.goods.lots.is_empty() {
            return;
        }
        let kept: BTreeSet<_> = self
            .party_items()
            .into_iter()
            .filter(|&id| self.is_valuable(id))
            .map(|id| id.0)
            .collect();
        self.goods.lots.retain(|id, _| kept.contains(id));
    }

    /// A partner already bought out is owed nothing on those units if the
    /// player changes their mind and sells before taking the trail.
    pub(crate) fn unpaid_price(&self, h: usize, id: ItemId, price: u32) -> u32 {
        if !self.goods.settled.contains(&h) {
            return price;
        }
        let count = self.item(id).count.max(1);
        let paid = self.goods.units(id, h).min(count);
        (u64::from(price) * u64::from(count - paid) / u64::from(count)) as u32
    }

    /// Visible value at the fence's ordinary rate, without revealing a
    /// stone's identity or letting a haggling roll change a partner's quote.
    pub(crate) fn kept_lots(&self, h: usize) -> Vec<(ItemId, String, u32)> {
        let mut lots = Vec::new();
        let rate = crate::data::data().camp.fence.pays as u32;
        for &key in self.goods.lots.keys() {
            let id = ItemId(key);
            let mut item = self.item(id).clone();
            let n = self.goods.units(id, h).min(item.count);
            if n == 0
                || (item.location == ItemLocation::Gone && !self.goods.given.contains(&key))
                || !self.is_valuable(id)
            {
                continue;
            }
            item.count = n;
            let name = if self.goods.given.contains(&key) {
                crate::burglars::goods_words()
                    .taken
                    .replace("{item}", &item.display_name())
            } else {
                item.display_name()
            };
            lots.push((id, name, item.value() * rate / 100));
        }
        lots
    }

    pub(crate) fn kept_value(&self, h: usize) -> u32 {
        self.kept_lots(h).iter().map(|(_, _, value)| *value).sum()
    }

    pub fn goods_question(&self) -> Option<Topic> {
        if !self.at_camp()
            || self.over.is_some()
            || self.silver_question().is_some()
            || self.goods.lots.is_empty()
        {
            return None;
        }
        self.hire
            .sharing
            .iter()
            .copied()
            .find(|&h| {
                self.loot_shares.contains_key(&h)
                    && !self.goods.settled.contains(&h)
                    && self.goods_due(h) > 0
            })
            .map(|h| Topic::Goods(h, None))
    }

    pub(crate) fn goods_due(&self, h: usize) -> u32 {
        (u64::from(self.kept_value(h)) * u64::from(self.loot_shares[&h]) / 100) as u32
    }

    pub(crate) fn goods_block(&self) -> Option<String> {
        self.goods_question()
            .map(|_| crate::burglars::goods_words().wait.clone())
    }

    // Never trade the player's old stones in a mixed stack, an equipped
    // item, something in a chest, or an object needed to progress.
    fn can_offer_find(&self, h: usize, id: ItemId, value: u32, due: u32) -> bool {
        let item = self.item(id);
        value >= due
            && self.goods.units(id, h) == item.count
            && item.container.is_none()
            && item.opens.is_none()
            && matches!(item.location,ItemLocation::Container(c) if self.carried_storages().contains(&c))
    }

    pub(crate) fn offer_find(&self, h: usize, id: ItemId) -> Option<Dialogue> {
        if self.goods_question() != Some(Topic::Goods(h, None)) {
            return None;
        }
        let (_, name, value) = self.kept_lots(h).into_iter().find(|(i, _, _)| *i == id)?;
        let due = self.goods_due(h);
        if !self.can_offer_find(h, id, value, due) {
            return None;
        }
        let t = crate::burglars::goods_words();
        let mut page = self.division_page(h, None, crate::silver::Division::Goods)?;
        page.line = t
            .confirm
            .replace("{item}", &name)
            .replace("{price}", &silver(value))
            .replace("{due}", &silver(due));
        page.replies = vec![
            Reply {
                words: t.cancel.clone(),
                check: None,
                next: Next::Page(Topic::Goods(h, None)),
            },
            Reply {
                words: t.give.replace("{item}", &name),
                check: None,
                next: Next::Act(crate::Action::KeepFinds(
                    h,
                    due,
                    crate::silver::Answer::Give(id, value),
                )),
            },
        ];
        Some(page)
    }

    pub(crate) fn give_find(&mut self, h: usize, id: ItemId, events: &mut Vec<crate::Event>) {
        let name = self.item(id).display_name();
        self.goods.given.insert(id.0);
        self.goods.settled.insert(h);
        self.destroy_item(id);
        let line = crate::burglars::goods_words()
            .passed
            .replace("{item}", &name);
        events.push(crate::Event::Message(format!(
            "{} — {line}",
            self.hire.hands[h].name
        )));
        events.push(crate::Event::Dialogue(Topic::Goods(h, Some(line))));
    }

    pub(crate) fn appraisal(&self, h: usize, start: usize) -> Option<Dialogue> {
        if self.goods_question() != Some(Topic::Goods(h, None)) {
            return None;
        }
        let t = crate::burglars::goods_words();
        let lots = self.kept_lots(h);
        let total = self.kept_value(h);
        let entries = lots.get(start..)?.iter().take(4);
        let mut replies = Vec::new();
        let due = self.goods_due(h);
        for (id, name, value) in entries {
            replies.push(Reply {
                words: t
                    .entry
                    .replace("{item}", name)
                    .replace("{price}", &silver(*value)),
                check: None,
                next: if self.can_offer_find(h, *id, *value, due) {
                    Next::Page(Topic::OfferFind(h, *id))
                } else {
                    Next::Unavailable
                },
            });
        }
        if replies.is_empty() {
            return None;
        }
        if start + replies.len() < lots.len() {
            replies.push(Reply {
                words: t.more.clone(),
                check: None,
                next: Next::Page(Topic::Appraisal(h, start + replies.len())),
            });
        }
        replies.push(Reply {
            words: t.back.clone(),
            check: None,
            next: Next::Page(Topic::Goods(h, None)),
        });
        Some(Dialogue {
            name: self.hire.hands[h].name.clone(),
            portrait: Portrait::Looter(self.silver.partners.get(&h).and_then(|p| p.face)),
            place: t.place.replace("{trade}", self.hire.hands[h].trade.name()),
            line: t
                .list
                .replace("{total}", &silver(total))
                .replace("{percent}", &self.loot_shares[&h].to_string())
                .replace("{due}", &silver(self.goods_due(h))),
            detail: if replies
                .iter()
                .any(|r| matches!(r.next, Next::Page(Topic::OfferFind(..))))
            {
                t.choose.clone()
            } else {
                String::new()
            },
            replies,
        })
    }
}
