//! Clothes and armour in layers: a shirt, a coat over it and a cloak over
//! both, with something for the head, the arms, the legs and the feet.
//!
//! What each piece stops, and what else it does to whoever wears it, is in
//! `data/items.ron`. The pieces of all layers add up.

use serde::{Deserialize, Serialize};

use crate::check::Modifier;
use crate::entity::{EquipSlot, Item, ItemId, ItemKind, ItemLocation, Quality};
use crate::world::World;
use crate::wound::Location;

/// What a piece does beside stopping blows. Every number is for one piece
/// and they add up over all that is worn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Wear {
    /// Points of noise on every step, and off Stealth.
    pub loud: i32,
    /// Takes away so much of the noise of what is under it.
    pub hush: i32,
    /// On Stealth.
    pub dark: i32,
    /// Off Dodge.
    pub stiff: i32,
    /// Off Detection.
    pub dim: i32,
    /// On climbing, and on keeping a footing.
    pub grip: i32,
    /// Tenths of a point of cold it keeps off each turn.
    pub warm: i32,
    /// Cloth that comes in colours.
    pub dyed: bool,
    /// Burns.
    pub cloth: bool,
}

/// The colours cloth comes in. An item keeps its own in `fuel`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dye {
    #[default]
    Undyed,
    Red,
    Green,
    Blue,
    Violet,
    Brown,
    Black,
    Grey,
}

impl Dye {
    pub const ALL: [Dye; 8] = [
        Self::Undyed,
        Self::Red,
        Self::Green,
        Self::Blue,
        Self::Violet,
        Self::Brown,
        Self::Black,
        Self::Grey,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Undyed => "undyed",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Violet => "violet",
            Self::Brown => "brown",
            Self::Black => "black",
            Self::Grey => "grey",
        }
    }
}

impl ItemKind {
    /// What it stops, and where.
    pub fn armour(self) -> &'static [(Location, i32)] {
        &self.def().armour
    }

    /// The most it stops anywhere.
    pub fn best_armour(self) -> i32 {
        self.armour().iter().map(|(_, n)| *n).max().unwrap_or(0)
    }

    pub fn worn(self) -> &'static Wear {
        &self.def().worn
    }

    /// What it does to its wearer, in a few words each.
    pub fn wear_words(self) -> Vec<String> {
        let w = self.worn();
        let sign = |n: i32, what: &str| (n != 0).then(|| format!("{n:+} {what}"));
        [
            (w.loud != 0).then(|| format!("-{} Stealth and louder steps", w.loud)),
            (w.hush != 0).then(|| "quiets one piece of loud armour".to_string()),
            sign(w.dark, "Stealth"),
            sign(-w.stiff, "Dodge"),
            sign(-w.dim, "Detection"),
            sign(w.grip, "climbing and footing"),
            (w.warm != 0).then(|| if w.warm > 1 { "warm" } else { "a little warm" }.to_string()),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Armour of worked metal: it draws lightning.
    pub fn is_metal_armour(self) -> bool {
        self.has_quality() && !self.armour().is_empty()
    }

    /// A quality this kind can have: some pieces are made of one metal only.
    pub fn cast(self, quality: Quality) -> Quality {
        Quality {
            material: self.def().metal.unwrap_or(quality.material),
            ..quality
        }
    }
}

impl Item {
    /// The colour of its cloth, for kinds that come in colours.
    pub fn dye(&self) -> Option<Dye> {
        self.kind
            .worn()
            .dyed
            .then(|| Dye::ALL[self.fuel as usize % Dye::ALL.len()])
    }
}

/// What a blow that lands on the body has to come through first, one time
/// in this many: an arm.
const ARM_IN_THE_WAY: u32 = 3;
const ARM: u64 = 0x0A12_70F6_E001;
const DYE: u64 = 0x00D1_E70F_E002;

impl World {
    fn worn_sum(&self, of: impl Fn(&Wear) -> i32) -> i32 {
        self.player()
            .equipment
            .iter()
            .flatten()
            .map(|i| of(self.item(*i).kind.worn()))
            .sum()
    }

    /// Damage stopped at a location by what the looter wears there.
    pub fn armour_at(&self, location: Location) -> i32 {
        self.player()
            .equipment
            .iter()
            .flatten()
            .filter_map(|i| {
                let item = self.item(*i);
                let (_, stops) = item.kind.armour().iter().find(|(at, _)| *at == location)?;
                Some((stops + item.quality.map_or(0, |q| q.armour_modifier())).max(0))
            })
            .sum()
    }

    /// What meets a blow that lands at a location. An arm is in the way of
    /// one blow in three to the body, and what is worn on it counts too.
    pub(crate) fn armour_met(&self, location: Location) -> i32 {
        let there = self.armour_at(location);
        let arms = match location {
            Location::Body => self.armour_at(Location::Arms),
            _ => 0,
        };
        // On dice of its own: whoever has bare arms rolls as before.
        let met = arms > 0
            && crate::craft::beside(&self.play_rng, ARM).below_incl(ARM_IN_THE_WAY - 1) == 0;
        there + if met { arms } else { 0 }
    }

    /// Noise of what the looter wears: each point is one more on every step
    /// and one off Stealth.
    pub fn worn_loud(&self) -> i32 {
        (self.worn_sum(|w| w.loud) - self.worn_sum(|w| w.hush)).max(0)
    }

    /// Off Dodge for stiff armour.
    pub(crate) fn worn_stiff(&self) -> i32 {
        self.worn_sum(|w| w.stiff)
    }

    /// Cold kept off by clothes, in tenths of a point a turn.
    pub fn worn_warm(&self) -> i32 {
        self.worn_sum(|w| w.warm)
    }

    pub(crate) fn dark_clothes(&self) -> Option<Modifier> {
        let n = self.worn_sum(|w| w.dark);
        (n != 0).then(|| Modifier::new("dark clothes", n))
    }

    pub(crate) fn narrow_sight(&self) -> Option<Modifier> {
        let n = self.worn_sum(|w| w.dim);
        (n != 0).then(|| Modifier::new("a closed helm", -n))
    }

    pub(crate) fn nailed_soles(&self) -> Option<Modifier> {
        let n = self.worn_sum(|w| w.grip);
        (n != 0).then(|| Modifier::new("nailed soles", n))
    }

    /// The colour a new piece of cloth has: its own dice, by its number.
    pub(crate) fn cloth_colour(&self, id: ItemId, kind: ItemKind) -> Option<Dye> {
        kind.worn()
            .dyed
            .then(|| crate::craft::beside(&self.play_rng, DYE ^ u64::from(id.0)).choose(&Dye::ALL))
    }

    /// Puts what a new looter wears in the colours they picked.
    pub(crate) fn dye_the_kit(&mut self) {
        for slot in EquipSlot::ALL {
            let Some(id) = self.player().equipment[slot.index()] else {
                continue;
            };
            if self.item(id).kind.worn().dyed {
                let outer = matches!(slot, EquipSlot::Over | EquipSlot::Head);
                let dye = if outer {
                    self.look.cloak
                } else {
                    self.look.cloth
                };
                self.items[id.0 as usize].fuel = dye as u32;
            }
        }
    }

    /// Before there were layers a tunic took the place of a coat.
    pub(crate) fn sort_layers(&mut self) {
        for slot in EquipSlot::ALL {
            let Some(id) = self.player().equipment[slot.index()] else {
                continue;
            };
            let slots = self.item(id).kind.equip_slots();
            if slots.contains(&slot) {
                continue;
            }
            let free = slots
                .iter()
                .copied()
                .find(|s| self.player().equipment[s.index()].is_none());
            if let Some(new) = free {
                self.player_mut().equipment[slot.index()] = None;
                self.player_mut().equipment[new.index()] = Some(id);
                self.items[id.0 as usize].location = ItemLocation::Equipped(new);
            }
        }
    }
}

/// How the slots are written in a save. There were eight, one after the
/// other, before there were layers. The 2 in front cannot begin an `Option`,
/// so a save of either kind says for itself which it is.
pub(crate) mod slots {
    use serde::de::{Error, SeqAccess, Visitor};
    use serde::ser::SerializeTuple;
    use serde::{Deserializer, Serializer};

    use crate::entity::{EquipSlot, ItemId};

    type Slots = [Option<ItemId>; EquipSlot::COUNT];
    const OLD: usize = 8;
    const LAYERED: u8 = 2;

    pub fn serialize<S: Serializer>(slots: &Slots, s: S) -> Result<S::Ok, S::Error> {
        let mut t = s.serialize_tuple(slots.len() + 1)?;
        t.serialize_element(&LAYERED)?;
        for slot in slots {
            t.serialize_element(slot)?;
        }
        t.end()
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Slots, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Slots;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("what is worn")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Slots, A::Error> {
                let short = || A::Error::custom("too few slots");
                let mut out = [None; EquipSlot::COUNT];
                let first: u8 = seq.next_element()?.ok_or_else(short)?;
                let rest = match first {
                    LAYERED => &mut out[..],
                    0 => &mut out[1..OLD],
                    1 => {
                        out[0] = Some(seq.next_element()?.ok_or_else(short)?);
                        &mut out[1..OLD]
                    }
                    _ => return Err(A::Error::custom("no such slot")),
                };
                for slot in rest {
                    *slot = seq.next_element()?.ok_or_else(short)?;
                }
                Ok(out)
            }
        }
        d.deserialize_tuple(EquipSlot::COUNT + 1, Read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::entity::{Condition, Material};
    use crate::rules::Character;

    fn looter(b: Background) -> World {
        World::new_practice(7, "Ysolde", b.character(), Some(b))
    }

    fn bare() -> World {
        let mut w = looter(Background::Thief);
        for id in w.player().equipment.into_iter().flatten() {
            if w.item(id).kind != ItemKind::Bag {
                w.destroy_item(id);
            }
        }
        w
    }

    fn put_on(w: &mut World, kind: ItemKind) -> ItemId {
        let slot = kind.equip_slots()[0];
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        w.spawn_item(kind, ItemLocation::Equipped(slot)).unwrap()
    }

    #[test]
    fn layers_go_on_together_and_add_up() {
        let mut w = bare();
        assert_eq!(w.armour_at(Location::Body), 0);
        for kind in [
            ItemKind::PaddedJack,
            ItemKind::ChainmailCoat,
            ItemKind::Surcoat,
        ] {
            put_on(&mut w, kind);
        }
        assert_eq!(w.armour_at(Location::Body), 4);
        assert_eq!(w.armour_at(Location::Arms), 0);
        put_on(&mut w, ItemKind::MailHauberk);
        assert_eq!(w.armour_at(Location::Body), 4);
        assert_eq!(w.armour_at(Location::Arms), 2);
        put_on(&mut w, ItemKind::Greaves);
        assert_eq!(w.armour_at(Location::Legs), 3);
    }

    #[test]
    fn an_arm_is_in_the_way_of_one_blow_in_three() {
        let mut w = bare();
        put_on(&mut w, ItemKind::LeatherCoat);
        put_on(&mut w, ItemKind::Gauntlets);
        let mut on_the_arm = 0;
        for _ in 0..600 {
            let before = w.play_rng.clone();
            match w.armour_met(Location::Body) {
                4 => on_the_arm += 1,
                n => assert_eq!(n, 1),
            }
            assert_eq!(w.play_rng, before, "it takes no roll from the game");
            assert_eq!(w.armour_met(Location::Legs), 0);
            w.play_rng.next_u64();
        }
        assert!((150..=250).contains(&on_the_arm), "{on_the_arm} of 600");
    }

    #[test]
    fn metal_is_loud_and_a_surcoat_quiets_one_piece_of_it() {
        let mut w = bare();
        assert_eq!(w.worn_loud(), 0);
        put_on(&mut w, ItemKind::Surcoat);
        assert_eq!(w.worn_loud(), 0, "there is nothing to quiet");
        put_on(&mut w, ItemKind::ChainmailCoat);
        assert_eq!(w.worn_loud(), 0);
        put_on(&mut w, ItemKind::ChainmailCoif);
        assert_eq!(w.worn_loud(), 1);
        put_on(&mut w, ItemKind::DarkCloak);
        assert_eq!(w.worn_loud(), 2);
        assert_eq!(w.dark_clothes(), Some(Modifier::new("dark clothes", 1)));
    }

    #[test]
    fn plate_is_stiff_and_a_great_helm_is_hard_to_see_out_of() {
        let mut w = bare();
        let light = w.defence(true).0;
        put_on(&mut w, ItemKind::Breastplate);
        assert_eq!(w.defence(true).0, light - 1);
        put_on(&mut w, ItemKind::LegPlates);
        assert_eq!(w.defence(true).0, light - 2);
        assert_eq!(w.narrow_sight(), None);
        put_on(&mut w, ItemKind::GreatHelm);
        assert_eq!(w.narrow_sight(), Some(Modifier::new("a closed helm", -1)));
    }

    #[test]
    fn the_old_bronze_is_never_of_another_metal() {
        let mut w = bare();
        let steel = Quality {
            material: Material::Steel,
            condition: Condition::Good,
        };
        for (kind, metal) in [
            (ItemKind::Cuirass, Material::Bronze),
            (ItemKind::Breastplate, Material::Steel),
        ] {
            let here = ItemLocation::Ground(w.player().pos);
            let id = w.spawn_item_with(kind, here, steel).unwrap();
            let q = w.item(id).quality.unwrap();
            assert_eq!((q.material, q.condition), (metal, Condition::Good));
        }
    }

    #[test]
    fn every_background_is_dressed() {
        for b in Background::ALL {
            let w = looter(b);
            for (kind, place) in b.kit() {
                if let crate::background::KitPlace::Worn(slot) = place {
                    let on = w.player().equipment[slot.index()].map(|i| w.item(i).kind);
                    assert_eq!(on, Some(*kind), "{}", b.name());
                }
            }
            let shirt = w.player().equipment[EquipSlot::Under.index()];
            assert_eq!(shirt.is_none(), b == Background::Barbarian, "{}", b.name());
            assert!(w.player().equipment[EquipSlot::Legs.index()].is_some());
        }
        let knight = looter(Background::Knight);
        let coat = knight.player().equipment[EquipSlot::Over.index()].unwrap();
        assert_eq!(knight.item(coat).display_name(), "red surcoat");
        assert_eq!(knight.worn_loud(), 0);
    }

    #[test]
    fn the_slots_of_an_old_save_are_read_and_the_tunic_goes_under() {
        #[derive(Serialize)]
        struct Old([Option<ItemId>; 8]);
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct New(#[serde(with = "slots")] [Option<ItemId>; EquipSlot::COUNT]);

        for first in [None, Some(ItemId(300))] {
            let mut old = [None; 8];
            old[0] = first;
            old[2] = Some(ItemId(7));
            old[7] = Some(ItemId(9));
            let mut new = [None; EquipSlot::COUNT];
            new[..8].copy_from_slice(&old);
            let mut bytes = postcard::to_allocvec(&Old(old)).unwrap();
            bytes.push(77);
            let (read, rest) = postcard::take_from_bytes::<New>(&bytes).unwrap();
            assert_eq!((read, rest), (New(new), &[77][..]));
            let again = postcard::to_allocvec(&New(new)).unwrap();
            assert_eq!(postcard::from_bytes::<New>(&again).unwrap(), New(new));
        }

        let mut w = World::new_practice(7, "Ysolde", Character::default(), None);
        let (under, body) = (EquipSlot::Under.index(), EquipSlot::Body.index());
        let tunic = w.player().equipment[under].unwrap();
        w.player_mut().equipment[under] = None;
        w.player_mut().equipment[body] = Some(tunic);
        w.items[tunic.0 as usize].location = ItemLocation::Equipped(EquipSlot::Body);
        w.sort_layers();
        assert_eq!(w.player().equipment[under], Some(tunic));
        assert_eq!(w.player().equipment[body], None);
        assert_eq!(
            w.item(tunic).location,
            ItemLocation::Equipped(EquipSlot::Under)
        );
    }

    #[test]
    fn warm_clothes_and_colours() {
        let mut w = bare();
        put_on(&mut w, ItemKind::FurCloak);
        put_on(&mut w, ItemKind::FurBoots);
        assert_eq!(w.worn_warm(), 6);
        let mut met = std::collections::BTreeSet::new();
        for _ in 0..60 {
            let here = ItemLocation::Ground(w.player().pos);
            let id = w.spawn_item(ItemKind::WoolCloak, here).unwrap();
            met.insert(w.item(id).display_name());
        }
        assert_eq!(met.len(), Dye::ALL.len(), "{met:?}");
        assert!(met.contains("undyed wool cloak"));
    }
}
