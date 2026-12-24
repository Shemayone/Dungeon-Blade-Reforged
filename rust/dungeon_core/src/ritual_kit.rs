//! A looter keeps small ritual supplies and reusable tools together. Lamps,
//! amphoras, water and bulk supplies remain real pack items. Work out the
//! complete payment before taking anything, including a drink from a skin.
use crate::action::{cost, Action};
use crate::camp::{silver, Prop, Trader};
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, StructureKind};
use crate::liquids::Liquid;
use crate::loot::Find;
use crate::rite::{Refuse, RiteRow};
use crate::ritual::{Ritual, RitualAction};
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Supply {
    Oil,
    Water,
    FreshBlood,
    Blood,
    Sulphur,
    SilverDust,
    GoldDust,
    Salt,
    Chalk,
    Candle,
    Thread,
    Crystal,
    AncientKey,
    Tinderbox,
    Dagger,
    Bowl,
    SilverDagger,
    Bell,
    Censer,
}

use Supply::*;

impl Supply {
    pub fn tool(self) -> bool {
        matches!(
            self,
            Tinderbox | Dagger | Bowl | SilverDagger | Bell | Censer
        )
    }

    pub fn name(self) -> &'static str {
        &WORDS.names[&self]
    }
}

type Lot = Vec<(Supply, u32)>;
type Coins = Vec<(ItemId, u32)>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    take: Lot,
    keep: Vec<Supply>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    recipes: HashMap<Ritual, Recipe>,
    stock: Lot,
    amphora_price: u32,
    well_percent: u32,
    work_turns: u32,
    coins_per_dust: (u32, u32),
    candle_yield: u32,
    thread_yield: u32,
    dust_limit: u32,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rules: Rules =
        ron::from_str(include_str!("../../../data/ritual_kit.ron")).expect("data/ritual_kit.ron");
    let mut stock = HashSet::new();
    for &(s, price) in &rules.stock {
        assert!(price > 0 && stock.insert(s));
        assert!(!matches!(s, Water | Oil | Blood | FreshBlood));
    }
    for rite in Ritual::ALL {
        let r = &rules.recipes[&rite];
        let mut sources = HashSet::new();
        for &(s, n) in &r.take {
            // Both blood entries can draw from the same amphora.
            assert!(sources.insert(if s == FreshBlood { Blood } else { s }));
            assert!(!s.tool() && n > 0 && WORDS.names.contains_key(&s));
            assert!(stock.contains(&s) || matches!(s, Water | Oil | Blood | FreshBlood));
        }
        for &s in &r.keep {
            assert!(s.tool() && stock.contains(&s) && sources.insert(s));
        }
    }
    rules
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    names: BTreeMap<Supply, String>,
    recipe: String,
    missing: String,
    supplies: String,
    tools: String,
    vessels: String,
    empty: String,
    stock: String,
    liquids: String,
    plentiful: String,
    shop: String,
    offer: String,
    pack: String,
    pack_note: String,
    refill: String,
    tool: String,
    jar: String,
    jar_note: String,
    price: String,
    funds: String,
    poor: String,
    witch: String,
    well: String,
    trade: String,
    grind_silver: String,
    grind_gold: String,
    coined: String,
    powder: String,
    paid: String,
    received: String,
    changed: String,
    made: String,
    grind: String,
    thread: String,
    candle: String,
    work: String,
    destroyed: String,
    used: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/ritual_kit.ron"))
        .expect("data/text/ritual_kit.ron")
});

fn list(lot: &[(Supply, u32)]) -> String {
    if lot.is_empty() {
        return WORDS.empty.clone();
    }
    lot.iter()
        .map(|(s, n)| {
            if s.tool() {
                s.name().to_owned()
            } else {
                format!("{} ×{}", s.name(), n)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RitualKit {
    pouch: BTreeMap<Supply, u32>,
}

impl RitualKit {
    fn count(&self, s: Supply) -> u32 {
        self.pouch.get(&s).copied().unwrap_or_default()
    }

    fn add(&mut self, s: Supply, n: u32) {
        let count = self.pouch.entry(s).or_default();
        *count = count.saturating_add(n);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Purchase {
    Pack(Ritual),
    Refill(Supply),
    Amphora,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KitAction {
    Inspect,
    Buy(Purchase, u32),
    Salvage(ItemId),
    GrindCoins(Supply),
}

fn action(a: KitAction) -> Action {
    Action::Ritual(RitualAction::Kit(a))
}

enum Source {
    Pouch(Supply, u32),
    Item(ItemId, u32),
    Drain(ItemId, u32),
}

#[derive(Default)]
struct Payment {
    take: Vec<Source>,
    missing: Lot,
}

struct Offer {
    contents: Lot,
    item: String,
    note: String,
    cost: u32,
}

/// What a rite uses up.
pub fn materials(r: Ritual) -> &'static [(Supply, u32)] {
    &RULES.recipes[&r].take
}

/// What a rite needs to hand and leaves whole.
pub fn tools(r: Ritual) -> &'static [Supply] {
    &RULES.recipes[&r].keep
}

/// The witch's counter, with the price of each thing in silver.
pub fn stock() -> &'static [(Supply, u32)] {
    &RULES.stock
}

fn price(s: Supply) -> Option<u32> {
    RULES.stock.iter().find(|(kind, _)| *kind == s).map(|p| p.1)
}

fn inspect(label: &str, price: String, note: String) -> RiteRow {
    RiteRow {
        label: label.to_owned(),
        price,
        note,
        live: false,
        act: action(KitAction::Inspect),
    }
}

impl World {
    pub fn preserved_blood(&self) -> u32 {
        self.rituals.bag.kit.count(Blood)
    }

    pub(crate) fn preserve_blood(&mut self, measures: u32) {
        self.rituals.bag.kit.add(Blood, measures);
    }

    pub(crate) fn ritual_recipe(&self, rite: Ritual) -> String {
        let r = &RULES.recipes[&rite];
        let take = list(&r.take);
        if r.keep.is_empty() {
            return take;
        }
        let keep = r
            .keep
            .iter()
            .map(|s| s.name())
            .collect::<Vec<_>>()
            .join(", ");
        WORDS
            .recipe
            .replace("{take}", &take)
            .replace("{keep}", &keep)
    }

    fn material_plan(&self, rite: Ritual) -> Payment {
        let r = &RULES.recipes[&rite];
        let kit = &self.rituals.bag.kit;
        let carried = self.carried_items();
        let mut plan = Payment::default();
        for &(s, n) in &r.take {
            if s == Water && (self.at_camp() || self.water_at_hand()) {
                continue;
            }
            let packed = kit.count(s).min(n);
            if packed > 0 {
                plan.take.push(Source::Pouch(s, packed));
            }
            let mut left = n - packed;
            for &i in &carried {
                if left == 0 {
                    break;
                }
                let item = self.item(i);
                let (available, vessel) = match (s, item.kind) {
                    (Chalk, ItemKind::Chalk)
                    | (Salt, ItemKind::Salt)
                    | (Oil, ItemKind::OilFlask) => (item.count.max(1), false),
                    (Water, ItemKind::Waterskin) => (item.fuel, true),
                    // Elven blood is worth more than any rite: it is
                    // never taken without asking.
                    (Blood | FreshBlood, ItemKind::BloodSkin)
                        if item.blood() != Some(crate::elven::Blood::Elf) =>
                    {
                        (1, true)
                    }
                    (_, ItemKind::Amphora) => {
                        let contents = match s {
                            Blood | FreshBlood => Liquid::Blood,
                            Oil => Liquid::Oil,
                            Water => Liquid::Water,
                            _ => continue,
                        };
                        if Liquid::in_amphora(item) != Some(contents) {
                            continue;
                        }
                        (1, true)
                    }
                    _ => continue,
                };
                if available == 0
                    || item.piece.is_some()
                    || item.errand.is_some()
                    || item.opens.is_some()
                    || self.promised(i)
                {
                    continue;
                }
                let used = available.min(left);
                left -= used;
                plan.take.push(if vessel {
                    Source::Drain(
                        i,
                        if item.kind == ItemKind::Amphora {
                            item.liquid_tag()
                        } else {
                            used
                        },
                    )
                } else {
                    Source::Item(i, used)
                });
            }
            if left > 0 {
                plan.missing.push((s, left));
            }
        }
        for &s in &r.keep {
            if kit.count(s) == 0 {
                plan.missing.push((s, 1));
            }
        }
        plan
    }

    pub(crate) fn missing_materials(&self, rite: Ritual) -> Option<String> {
        let p = self.material_plan(rite);
        (!p.missing.is_empty()).then(|| WORDS.missing.replace("{list}", &list(&p.missing)))
    }

    pub(crate) fn consume_materials(&mut self, rite: Ritual, events: &mut Vec<Event>) -> bool {
        let p = self.material_plan(rite);
        if !p.missing.is_empty() {
            events.push(Event::Message(
                WORDS.missing.replace("{list}", &list(&p.missing)),
            ));
            return false;
        }
        for source in p.take {
            match source {
                Source::Pouch(s, n) => {
                    let pouch = &mut self.rituals.bag.kit.pouch;
                    let count = pouch.get_mut(&s).unwrap();
                    *count -= n;
                    if *count == 0 {
                        pouch.remove(&s);
                    }
                }
                Source::Item(i, n) => {
                    for _ in 0..n {
                        self.use_up(i);
                    }
                }
                Source::Drain(i, _) if self.item(i).kind == ItemKind::BloodSkin => {
                    self.empty_vessel(i)
                }
                Source::Drain(i, n) => self.items[i.0 as usize].fuel -= n,
            }
        }
        events.push(Event::Message(
            WORDS
                .used
                .replace("{list}", &list(&RULES.recipes[&rite].take)),
        ));
        true
    }

    // At the last rung there is no trader willing to deal. The old well
    // takes an offering in silver, so the final rite is still possible.
    fn kit_at_well(&self) -> bool {
        self.mark_refusal() == Refuse::All
    }

    fn kit_bar(&self) -> Option<&'static str> {
        if self.kit_at_well() {
            let here = self.player().pos;
            let well = self.at_camp()
                && self.structures().any(|(_, s)| {
                    !s.gone && s.kind == StructureKind::Prop(Prop::Well) && s.pos.is_adjacent(here)
                });
            (!well).then_some(&WORDS.well)
        } else {
            (!self.at_camp() || !self.person_in_reach(Trader::Witch)).then_some(&WORDS.witch)
        }
    }

    fn kit_offer(&self, purchase: Purchase) -> Option<Offer> {
        let kit = &self.rituals.bag.kit;
        let (contents, item, note) = match purchase {
            Purchase::Pack(r) => {
                if !self.knows_ritual(r) {
                    return None;
                }
                let mut lot = self.material_plan(r).missing;
                lot.retain(|(s, _)| price(*s).is_some());
                if lot.is_empty() {
                    return None;
                }
                let note = WORDS.pack_note.replace("{list}", &list(&lot));
                (lot, WORDS.pack.replace("{rite}", r.name()), note)
            }
            Purchase::Refill(s) => {
                if s.tool() && kit.count(s) != 0 {
                    return None;
                }
                let note = if s.tool() {
                    WORDS.tool.clone()
                } else {
                    WORDS.refill.replace("{count}", &kit.count(s).to_string())
                };
                (vec![(s, 1)], s.name().to_owned(), note)
            }
            Purchase::Amphora => (vec![], WORDS.jar.clone(), WORDS.jar_note.clone()),
        };
        let mut silver = if matches!(purchase, Purchase::Amphora) {
            RULES.amphora_price
        } else {
            0
        };
        for &(s, n) in &contents {
            silver += price(s)? * n;
        }
        let rate = if self.kit_at_well() {
            RULES.well_percent
        } else {
            100 + self.mark_surcharge()
        };
        Some(Offer {
            contents,
            item,
            note,
            cost: (silver * 10 * rate).div_ceil(100),
        })
    }

    fn kit_purchase(&mut self, purchase: Purchase, quoted: u32, events: &mut Vec<Event>) -> u32 {
        if let Some(reason) = self.kit_bar() {
            events.push(Event::Message(reason.to_owned()));
            return cost::FREE;
        }
        let Some(offer) = self.kit_offer(purchase).filter(|o| o.cost == quoted) else {
            events.push(Event::Message(WORDS.changed.clone()));
            return cost::FREE;
        };
        if !self.pay(quoted, events) {
            events.push(Event::Message(WORDS.poor.clone()));
            return cost::FREE;
        }
        let bought = if purchase == Purchase::Amphora {
            self.hand(Find::plain(ItemKind::Amphora), events);
            WORDS.jar.clone()
        } else {
            for &(s, n) in &offer.contents {
                self.rituals.bag.kit.add(s, n);
            }
            list(&offer.contents)
        };
        let line = if self.kit_at_well() {
            &WORDS.received
        } else {
            &WORDS.paid
        };
        events.push(Event::Message(
            line.replace("{list}", &bought)
                .replace("{price}", &silver(quoted)),
        ));
        events.push(Event::Paid);
        cost::WAIT
    }

    /// Only loose, ordinary material may be cut up. An engraved key is
    /// supplied separately, never taken from the player's set of door keys.
    fn kit_salvage(&self, i: ItemId) -> Option<(Supply, u32, &'static str)> {
        let it = self.item(i);
        if matches!(it.location, ItemLocation::Equipped(_))
            || it.notable
            || it.gem.is_some()
            || it.piece.is_some()
            || it.errand.is_some()
            || it.opens.is_some()
            || self.promised(i)
            || self.claimed_by(i).is_some()
            || self
                .haunt
                .as_ref()
                .and_then(|h| h.piece)
                .is_some_and(|(id, _)| id == i)
        {
            return None;
        }
        match it.kind {
            ItemKind::Bandage | ItemKind::BurialCloth => {
                Some((Thread, RULES.thread_yield, &WORDS.thread))
            }
            ItemKind::Wax => Some((Candle, RULES.candle_yield, &WORDS.candle)),
            ItemKind::Chalice
            | ItemKind::Goblet
            | ItemKind::Ring
            | ItemKind::Plate
            | ItemKind::Necklace
            | ItemKind::Torc
            | ItemKind::Brooch
            | ItemKind::ArmRing
            | ItemKind::Earrings
            | ItemKind::Earring
            | ItemKind::Hairpin
            | ItemKind::Circlet
            | ItemKind::BeltBuckle
            | ItemKind::CloakChain
            | ItemKind::SealRing
            | ItemKind::WideCuff
            | ItemKind::Anklet
            | ItemKind::CollarPlate
            | ItemKind::ScabbardFittings
            | ItemKind::CandleHolder
            | ItemKind::IncenseBurner
            | ItemKind::HandBell => {
                if self.goods_question().is_some() || self.silver_question().is_some() {
                    return None;
                }
                let powder = match it.make {
                    Some(Make::Silver) => SilverDust,
                    Some(Make::Gold) => GoldDust,
                    _ => return None,
                };
                let yield_count = it.value() / (price(powder)? * 10);
                Some((powder, yield_count.clamp(1, RULES.dust_limit), &WORDS.grind))
            }
            _ => None,
        }
    }

    /// Grinding only accepts the actual metal. Never reach into the fence's
    /// ledger or convert change from a stack of a different denomination.
    fn coins_for_dust(&self, powder: Supply) -> Option<(Coins, String)> {
        let (metal, needed, label) = match powder {
            SilverDust => (Make::Silver, RULES.coins_per_dust.0, &WORDS.grind_silver),
            GoldDust => (Make::Gold, RULES.coins_per_dust.1, &WORDS.grind_gold),
            _ => return None,
        };
        let mut left = needed;
        let mut plan = vec![];
        for id in self.carried_coins() {
            let coin = self.item(id);
            if coin.make == Some(metal)
                && coin.piece.is_none()
                && coin.errand.is_none()
                && !coin.notable
            {
                let n = left.min(coin.count);
                plan.push((id, n));
                left -= n;
                if left == 0 {
                    return Some((plan, label.replace("{n}", &needed.to_string())));
                }
            }
        }
        None
    }

    pub(crate) fn kit_act(&mut self, a: KitAction, events: &mut Vec<Event>) -> u32 {
        match a {
            KitAction::Inspect => cost::FREE,
            KitAction::Buy(purchase, quoted) => self.kit_purchase(purchase, quoted, events),
            KitAction::GrindCoins(s) => {
                let Some((coins, _)) = self.coins_for_dust(s) else {
                    events.push(Event::Message(WORDS.changed.clone()));
                    return cost::FREE;
                };
                for (id, n) in coins {
                    if let Some(count) = self.silver.counted.get_mut(&id.0) {
                        *count = count.saturating_sub(n);
                    }
                    for _ in 0..n {
                        self.use_up(id);
                    }
                }
                self.rituals.bag.kit.add(s, 1);
                events.push(Event::Message(WORDS.coined.replace("{item}", s.name())));
                RULES.work_turns * cost::WAIT
            }
            KitAction::Salvage(i) => {
                let Some((s, n, _)) = self
                    .carried_items()
                    .contains(&i)
                    .then(|| self.kit_salvage(i))
                    .flatten()
                else {
                    events.push(Event::Message(WORDS.changed.clone()));
                    return cost::FREE;
                };
                let name = self.item(i).display_name();
                self.use_up(i);
                self.rituals.bag.kit.add(s, n);
                events.push(Event::Message(
                    WORDS
                        .made
                        .replace("{item}", &name)
                        .replace("{list}", &list(&[(s, n)])),
                ));
                RULES.work_turns * cost::WAIT
            }
        }
    }

    pub(crate) fn kit_rows(&self) -> Vec<RiteRow> {
        let t = &*WORDS;
        let kit = &self.rituals.bag.kit;
        let carried = self.carried_items();
        let detail = |tools: bool| {
            let entries = kit
                .pouch
                .iter()
                .filter(|(s, _)| s.tool() == tools && **s != Blood)
                .map(|(&s, &n)| (s, n))
                .collect::<Lot>();
            t.stock.replace("{list}", &list(&entries))
        };
        let vessels = |liquid: Liquid| {
            carried
                .iter()
                .filter(|&&i| Liquid::in_amphora(self.item(i)) == Some(liquid))
                .count() as u32
        };
        let water = if self.at_camp() || self.water_at_hand() {
            t.plentiful.clone()
        } else {
            let drinks = carried
                .iter()
                .map(|&i| self.item(i))
                .filter(|it| it.kind == ItemKind::Waterskin)
                .map(|it| it.fuel)
                .sum::<u32>();
            list(&[(Water, vessels(Liquid::Water) + drinks)])
        };
        let liquids = t
            .liquids
            .replace("{kept}", &self.preserved_blood().to_string())
            .replace("{fresh}", &vessels(Liquid::Blood).to_string())
            .replace(
                "{oil}",
                &(vessels(Liquid::Oil) + self.carried_count(ItemKind::OilFlask)).to_string(),
            )
            .replace("{water}", &water);
        let funds = if self.at_camp() {
            self.funds()
        } else {
            self.purse()
        };
        let money = t.funds.replace("{price}", &silver(funds));
        let mut rows = vec![
            inspect(&t.supplies, money, detail(false)),
            inspect(&t.tools, String::new(), detail(true)),
            inspect(&t.vessels, String::new(), liquids),
        ];
        let bar = self.kit_bar();
        let verb = if self.kit_at_well() {
            &t.offer
        } else {
            &t.shop
        };
        if let Some(reason) = bar {
            rows.push(inspect(&t.trade, String::new(), reason.to_owned()));
        }
        for s in [SilverDust, GoldDust] {
            if let Some((_, label)) = self.coins_for_dust(s) {
                rows.push(RiteRow {
                    label,
                    price: t.work.replace("{turns}", &RULES.work_turns.to_string()),
                    note: t.powder.replace("{item}", s.name()),
                    live: true,
                    act: action(KitAction::GrindCoins(s)),
                });
            }
        }
        for &i in &carried {
            if let Some((s, n, work)) = self.kit_salvage(i) {
                rows.push(RiteRow {
                    label: work.replace("{item}", &self.item(i).display_name()),
                    price: t.work.replace("{turns}", &RULES.work_turns.to_string()),
                    note: t.destroyed.replace("{list}", &list(&[(s, n)])),
                    live: true,
                    act: action(KitAction::Salvage(i)),
                });
            }
        }
        if self.at_camp() {
            let packs = Ritual::ALL.into_iter().map(Purchase::Pack);
            let stock = RULES.stock.iter().map(|&(s, _)| Purchase::Refill(s));
            for p in packs.chain([Purchase::Amphora]).chain(stock) {
                if let Some(o) = self.kit_offer(p) {
                    let reason = bar.or_else(|| (funds < o.cost).then_some(t.poor.as_str()));
                    let label = if matches!(p, Purchase::Pack(_)) {
                        o.item
                    } else {
                        verb.replace("{item}", &o.item)
                    };
                    rows.push(RiteRow {
                        label,
                        price: t.price.replace("{price}", &silver(o.cost)),
                        note: if let Some(why) = reason {
                            format!("{why} {}", o.note)
                        } else {
                            o.note
                        },
                        live: reason.is_none(),
                        act: action(KitAction::Buy(p, o.cost)),
                    });
                }
            }
        }
        rows
    }

    /// The smoke encounter still pays every ingredient through the ordinary
    /// preparation action. Distilling blood starts with a real, filled jar.
    pub fn qa_supply_kit(&mut self) {
        for &(s, _) in &RULES.stock {
            self.rituals
                .bag
                .kit
                .pouch
                .insert(s, if s.tool() { 1 } else { 40 });
        }
        let Some(bag) = self.player_bag() else {
            return;
        };
        let into = ItemLocation::Container(bag);
        if let Some(i) = self.spawn_item(ItemKind::Amphora, into) {
            self.items[i.0 as usize].fuel = Liquid::Blood as u32;
        }
        for kind in [
            ItemKind::OilLamp,
            ItemKind::OilFlask,
            ItemKind::OilLamp,
            ItemKind::OilFlask,
            ItemKind::Waterskin,
        ] {
            self.spawn_item(kind, into);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::geom::Dir8;

    fn room() -> World {
        let mut w = World::from_rows(
            &[
                "#########",
                "#.......#",
                "#.@.....#",
                "#.......#",
                "#########",
            ],
            Background::Mage,
            42,
        );
        for id in w.carried_items() {
            if !matches!(w.item(id).location, ItemLocation::Equipped(_)) {
                w.destroy_item(id);
            }
        }
        w
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().unwrap();
        w.spawn_item(kind, ItemLocation::Container(bag)).unwrap()
    }

    fn stock(w: &World, s: Supply) -> u32 {
        w.rituals.bag.kit.count(s)
    }

    fn beside(w: &mut World, kind: StructureKind) {
        let at = w
            .structures()
            .find(|(_, s)| s.kind == kind && !s.gone)
            .unwrap()
            .1
            .pos;
        let pos = Dir8::ALL
            .into_iter()
            .map(|d| d.delta())
            .map(|(x, y)| at.offset(x, y))
            .find(|&p| w.is_passable(p))
            .unwrap();
        w.player_mut().pos = pos;
        w.refresh_sight();
    }

    fn camp() -> World {
        let b = Background::Mage;
        let mut w = World::new_practice(9, "Ada", b.character(), Some(b));
        w.start_at_camp(300);
        w
    }

    #[test]
    fn every_recipe_uses_supplies_once_and_keeps_its_tools() {
        let mut w = room();
        w.qa_supply_kit();
        w.preserve_blood(2);
        for r in Ritual::ALL {
            let mut field = w.clone();
            let recipe = &RULES.recipes[&r];
            assert!(!field.ritual_recipe(r).is_empty());
            assert_eq!(field.missing_materials(r), None, "{r:?}");
            assert!(field.consume_materials(r, &mut vec![]));
            for &(s, n) in &recipe.take {
                if matches!(s, Water | Oil | FreshBlood) {
                    continue;
                }
                assert_eq!(
                    field.rituals.bag.kit.count(s) + n,
                    w.rituals.bag.kit.count(s)
                );
            }
            for &tool in &recipe.keep {
                assert_eq!(field.rituals.bag.kit.count(tool), 1);
            }
        }
        let kit = &w.rituals.bag.kit;
        let bytes = postcard::to_allocvec(kit).unwrap();
        assert_eq!(&postcard::from_bytes::<RitualKit>(&bytes).unwrap(), kit);
    }

    #[test]
    fn blood_requires_a_real_vessel_to_preserve_and_cannot_be_distilled_twice() {
        let mut w = room();
        let pot = give(&mut w, ItemKind::Amphora);
        w.items[pot.0 as usize].fuel = Liquid::Blood as u32;
        let salt = give(&mut w, ItemKind::Salt);
        w.rituals.bag.kit.add(Candle, 1);
        let rite = Ritual::BloodPreservation;
        assert!(!w.consume_materials(rite, &mut vec![]), "missing bowl");
        assert_eq!(w.amphora_contents(pot), Some(Liquid::Blood));
        assert_eq!(stock(&w, Candle), 1);
        assert_ne!(w.item(salt).location, ItemLocation::Gone);
        w.rituals.bag.kit.add(Bowl, 1);
        assert!(w.consume_materials(rite, &mut vec![]));
        w.preserve_blood(2);
        assert_eq!(w.amphora_contents(pot), None);
        assert!(w.carried_items().contains(&pot));
        assert_eq!(w.item(salt).location, ItemLocation::Gone);
        assert_eq!(w.preserved_blood(), 2);
        w.rituals.bag.kit.add(Salt, 1);
        w.rituals.bag.kit.add(Candle, 1);
        assert!(w
            .missing_materials(rite)
            .unwrap()
            .contains(FreshBlood.name()));
        assert!(!w.consume_materials(rite, &mut vec![]));
        assert_eq!(w.preserved_blood(), 2);
    }

    #[test]
    fn an_amphora_can_complete_a_short_measure_and_the_skin_loses_one_drink() {
        let mut w = room();
        w.qa_supply_kit();
        w.preserve_blood(1);
        assert!(w.consume_materials(Ritual::BloodPact, &mut vec![]));
        assert_eq!(w.preserved_blood(), 0);
        let pot = w
            .carried_items()
            .into_iter()
            .find(|&i| w.item(i).kind == ItemKind::Amphora)
            .unwrap();
        let skin = w
            .carried_items()
            .into_iter()
            .find(|&i| w.item(i).kind == ItemKind::Waterskin)
            .unwrap();
        assert_eq!(w.item(pot).fuel, 0);
        let drinks = w.item(skin).fuel;
        w.items[pot.0 as usize].fuel = Liquid::Oil as u32;
        let oil = w
            .carried_items()
            .into_iter()
            .find(|&i| w.item(i).kind == ItemKind::OilFlask)
            .unwrap();
        w.destroy_item(oil);
        assert!(w.consume_materials(Ritual::Unseal, &mut vec![]));
        assert_eq!(w.item(pot).fuel, 0);
        assert_eq!(w.item(skin).fuel + 1, drinks);
        assert_eq!(w.carried_count(ItemKind::OilFlask), 0);
    }

    #[test]
    fn a_kit_quote_is_local_and_stale_or_unauthorized_orders_take_nothing() {
        let mut w = camp();
        w.set_marks(0);
        w.teach(Ritual::BloodPreservation.legacy());
        let p = Purchase::Pack(Ritual::BloodPreservation);
        let price = w.kit_offer(p).unwrap().cost;
        let request = KitAction::Buy(p, price);
        let funds = w.funds();
        assert_eq!(w.kit_act(request, &mut vec![]), 0);
        beside(&mut w, StructureKind::CampFolk(Trader::Witch));
        assert!(w
            .kit_rows()
            .iter()
            .any(|r| r.act == action(request) && r.live));
        assert_eq!(
            w.kit_act(KitAction::Buy(Purchase::Refill(Blood), 0), &mut vec![]),
            0
        );
        assert_eq!(w.kit_act(KitAction::Buy(p, 0), &mut vec![]), 0);
        assert_eq!(w.funds(), funds);
        w.perform(action(request));
        assert_eq!(w.funds(), funds - price);
        assert_eq!(stock(&w, Bowl), 1);
        assert_eq!(stock(&w, Candle), 1);
        assert_eq!(w.preserved_blood(), 0);
        assert_eq!(w.kit_act(request, &mut vec![]), 0);
        assert_eq!(w.funds(), funds - price);
    }

    #[test]
    fn the_marked_can_still_equip_the_blood_rite_at_the_well() {
        let mut w = camp();
        w.teach(Ritual::TheBloodRite.legacy());
        let p = Purchase::Pack(Ritual::TheBloodRite);
        w.set_marks(0);
        let normal = w.kit_offer(p).unwrap().cost;
        w.set_marks(6);
        let price = w.kit_offer(p).unwrap().cost;
        assert_eq!(price, normal * 2);
        let order = KitAction::Buy(p, price);
        beside(&mut w, StructureKind::CampFolk(Trader::Witch));
        assert_eq!(w.kit_act(order, &mut vec![]), 0);
        beside(&mut w, StructureKind::Prop(Prop::Well));
        assert_eq!(w.kit_act(order, &mut vec![]), cost::WAIT);
        let jar = Purchase::Amphora;
        let cost = w.kit_offer(jar).unwrap().cost;
        assert_eq!(
            w.kit_act(KitAction::Buy(jar, cost), &mut vec![]),
            cost::WAIT
        );
        assert_eq!(w.carried_count(ItemKind::Amphora), 1);
        w.preserve_blood(2);
        assert_eq!(w.missing_materials(Ritual::TheBloodRite), None);
    }

    #[test]
    fn salvage_accepts_only_ordinary_items_and_coins_of_the_right_metal() {
        let mut w = room();
        let cup = give(&mut w, ItemKind::Goblet);
        w.items[cup.0 as usize].make = Some(Make::Silver);
        let work = KitAction::Salvage(cup);
        assert!(w.kit_rows().iter().any(|r| r.act == action(work) && r.live));
        w.items[cup.0 as usize].errand = Some(2);
        assert_eq!(w.kit_act(work, &mut vec![]), 0);
        assert_eq!(
            w.kit_act(KitAction::Salvage(ItemId(u32::MAX)), &mut vec![]),
            0
        );
        w.items[cup.0 as usize].errand = None;
        assert!(w.kit_act(work, &mut vec![]) > 0);
        assert_eq!(stock(&w, SilverDust), 5);
        assert_eq!(w.item(cup).location, ItemLocation::Gone);
        let wax = give(&mut w, ItemKind::Wax);
        assert!(w.kit_act(KitAction::Salvage(wax), &mut vec![]) > 0);
        assert_eq!(stock(&w, Candle), 2);
        let linen = give(&mut w, ItemKind::Bandage);
        assert!(w.kit_act(KitAction::Salvage(linen), &mut vec![]) > 0);
        assert_eq!(stock(&w, Thread), 1);
        let coins = give(&mut w, ItemKind::Coins);
        let stack = &mut w.items[coins.0 as usize];
        stack.make = Some(Make::Silver);
        stack.count = 10;
        w.silver.counted.insert(coins.0, 10);
        assert_eq!(w.kit_act(KitAction::GrindCoins(GoldDust), &mut vec![]), 0);
        assert!(w.kit_act(KitAction::GrindCoins(SilverDust), &mut vec![]) > 0);
        assert_eq!(w.item(coins).count, 2);
        assert_eq!(w.silver.counted[&coins.0], 2);
        assert_eq!(stock(&w, SilverDust), 6);
    }
}
