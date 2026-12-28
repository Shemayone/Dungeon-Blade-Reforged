//! How well a grave good is made, and what is to be seen on it.
//!
//! A ring or a cup has a [`Grade`], from bare to peerless, which touches its
//! price, and a seed, from which its description is put together: what it is
//! made of, what it is set with and how the stones are cut, and what is
//! pictured on it ([`Item::craft_words`]). Bare things, most of a pauper's
//! copper, have nothing on them worth a word.
//!
//! Grade and seed travel in the item's `fuel`, which such things have no
//! other use for, so they survive packing, sale and the shelf without a new
//! field in every save. An amphora keeps its liquid there as well
//! ([`Item::liquid_tag`]). A thing from an older save has neither, and is
//! described as it always was.
//!
//! This module also has the budget a tomb was given ([`World::fortune_at`]):
//! most are ordinary, some were filled poorly, and a few are far richer than
//! anything about them says.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::entity::{Item, ItemId, ItemKind, Make};
use crate::geom::GridPos;
use crate::loot::Rank;
use crate::rng::Rng;
use crate::world::World;

/// How well a thing is made.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Grade {
    /// Nothing on it worth a word.
    Bare,
    /// A line or two.
    Simple,
    Fine,
    Masterly,
    Peerless,
}

impl Grade {
    pub const ALL: [Grade; 5] = [
        Self::Bare,
        Self::Simple,
        Self::Fine,
        Self::Masterly,
        Self::Peerless,
    ];

    /// What the work does to the price of the metal, in tenths.
    pub fn price_x10(self) -> u32 {
        rules().price_x10[self as usize]
    }

    /// The next plainer one, down to the simple.
    pub(crate) fn plainer(self) -> Grade {
        Self::ALL[(self as usize).saturating_sub(1).max(1)]
    }

    fn lifted(self, by: u32) -> Grade {
        Self::ALL[(self as usize + by as usize).min(Self::ALL.len() - 1)]
    }
}

/// The budget a tomb was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Fortune {
    Poor,
    Ordinary,
    Rich,
    Hoard,
    Ransom,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    id: Fortune,
    share: u32,
    percent: u32,
    /// The same in the other mounds of the first tier, and under a cairn.
    shallow: u32,
    cairn: u32,
    lift: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Windfall {
    per_mille: u32,
    times: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    price_x10: [u32; 5],
    bare: [u32; 4],
    wishes: Vec<(Rank, (u32, u32, u32))>,
    fortunes: Vec<Given>,
    windfall: Windfall,
    coin_most: i32,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/craft.ron")).expect("data/craft.ron")
});

fn rules() -> &'static Rules {
    &RULES
}

impl Fortune {
    pub const ALL: [Fortune; 5] = [
        Self::Poor,
        Self::Ordinary,
        Self::Rich,
        Self::Hoard,
        Self::Ransom,
    ];

    fn row(self) -> &'static Given {
        let row = rules().fortunes.iter().find(|g| g.id == self);
        row.expect("every fortune has its row in data/craft.ron")
    }

    /// Percent of the usual worth of a roll.
    pub fn percent(self) -> u32 {
        self.row().percent
    }

    /// The same in the shallow graves of the first tier.
    pub fn in_shallows(self) -> u32 {
        self.row().shallow
    }

    /// The same under a cairn.
    pub fn under_cairns(self) -> u32 {
        self.row().cairn
    }

    /// How many steps better its goods were ordered.
    fn lift(self) -> u32 {
        self.row().lift
    }

    fn of(roll: u64) -> Fortune {
        let all: u32 = rules().fortunes.iter().map(|g| g.share).sum();
        let mut at = (roll % u64::from(all)) as u32;
        for given in &rules().fortunes {
            if at < given.share {
                return given.id;
            }
            at -= given.share;
        }
        Fortune::Ordinary
    }
}

/// Coin is never counted from more than this percent of a roll's usual worth.
pub(crate) fn coin_most() -> i32 {
    rules().coin_most
}

/// A stream beside `rng`, which is not moved on: what is drawn from it
/// changes nothing that comes after.
pub(crate) fn beside(rng: &Rng, salt: u64) -> Rng {
    Rng::new(rng.clone().next_u64() ^ salt)
}

/// How many times its usual worth this one roll is worth: once, or on a
/// rare day a great deal more.
pub(crate) fn windfall(rng: &mut Rng) -> i32 {
    if rng.below_incl(999) < rules().windfall.per_mille {
        rules().windfall.times
    } else {
        1
    }
}

/// How well a good was ordered to be made, for one of a rank, in a tomb
/// with such a budget. Whether it was paid for is another matter.
pub(crate) fn wish(rng: &mut Rng, rank: Rank, fortune: Fortune) -> Grade {
    let row = rules().wishes.iter().find(|(r, _)| *r == rank);
    let (fine, masterly, peerless) = row.map_or((0, 0, 0), |(_, w)| *w);
    let roll = rng.below_incl(999);
    let grade = if roll < peerless {
        Grade::Peerless
    } else if roll < peerless + masterly {
        Grade::Masterly
    } else if roll < peerless + masterly + fine {
        Grade::Fine
    } else {
        Grade::Simple
    };
    grade.lifted(fortune.lift())
}

/// The shapes the words go by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
enum Shape {
    Finger,
    Arm,
    Neck,
    Torc,
    Brooch,
    Cup,
    Horn,
    Dish,
    Jar,
    Figure,
    Mask,
    Ear,
    Pin,
    Crown,
    Buckle,
    Chain,
    Seal,
    Cuff,
    Ankle,
    Collar,
    Mount,
    Comb,
    Mirror,
    Candle,
    Censer,
    Bell,
    Cloth,
    God,
    Box,
}

impl Shape {
    fn of(kind: ItemKind) -> Option<Shape> {
        Some(match kind {
            ItemKind::Ring | ItemKind::GemRing => Self::Finger,
            ItemKind::ArmRing => Self::Arm,
            ItemKind::Necklace | ItemKind::GemNecklace => Self::Neck,
            ItemKind::Torc => Self::Torc,
            ItemKind::Brooch => Self::Brooch,
            ItemKind::Chalice | ItemKind::Goblet => Self::Cup,
            ItemKind::DrinkingHorn => Self::Horn,
            ItemKind::Plate | ItemKind::Bowl => Self::Dish,
            ItemKind::Amphora | ItemKind::Urn | ItemKind::OrganJar | ItemKind::LiddedJar => {
                Self::Jar
            }
            ItemKind::Figurine => Self::Figure,
            ItemKind::BurialMask => Self::Mask,
            ItemKind::Earrings | ItemKind::Earring => Self::Ear,
            ItemKind::Hairpin => Self::Pin,
            ItemKind::Circlet => Self::Crown,
            ItemKind::BeltBuckle => Self::Buckle,
            ItemKind::CloakChain => Self::Chain,
            ItemKind::SealRing => Self::Seal,
            ItemKind::WideCuff => Self::Cuff,
            ItemKind::Anklet => Self::Ankle,
            ItemKind::CollarPlate => Self::Collar,
            ItemKind::ScabbardFittings => Self::Mount,
            ItemKind::IvoryComb => Self::Comb,
            ItemKind::BronzeMirror => Self::Mirror,
            ItemKind::CandleHolder => Self::Candle,
            ItemKind::IncenseBurner => Self::Censer,
            ItemKind::HandBell => Self::Bell,
            ItemKind::GraveCloth => Self::Cloth,
            ItemKind::SmallGod => Self::God,
            ItemKind::IvoryBox => Self::Box,
            _ => return None,
        })
    }

    /// Room for a whole scene, and not only a single thing.
    fn broad(self) -> bool {
        matches!(
            self,
            Self::Cup
                | Self::Horn
                | Self::Dish
                | Self::Jar
                | Self::Mask
                | Self::Collar
                | Self::Mirror
                | Self::Cloth
                | Self::Box
        )
    }
}

/// What it is made of, for the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
enum Stuff {
    Clay,
    Copper,
    Bronze,
    Silver,
    Gold,
    Ivory,
    Linen,
}

impl Stuff {
    fn of(kind: ItemKind, make: Option<Make>) -> Stuff {
        match make {
            _ if matches!(kind, ItemKind::IvoryComb | ItemKind::IvoryBox) => Self::Ivory,
            _ if kind == ItemKind::GraveCloth => Self::Linen,
            _ if kind == ItemKind::BronzeMirror => Self::Bronze,
            // Pottery is clay where metal would be copper.
            _ if !kind.has_make() => Self::Clay,
            Some(Make::Copper) if kind == ItemKind::Figurine => Self::Clay,
            None | Some(Make::Copper) => Self::Copper,
            Some(Make::Bronze) => Self::Bronze,
            Some(Make::Silver) => Self::Silver,
            Some(Make::Gold) => Self::Gold,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Clay => "clay",
            Self::Copper => "copper",
            Self::Bronze => "bronze",
            Self::Silver => "silver",
            Self::Gold => "gold",
            Self::Ivory => "ivory",
            Self::Linen => "linen",
        }
    }
}

/// How a stone or a tooth can be worked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
enum Cut {
    Hard,
    Soft,
    Whole,
}

/// A line and what it fits. Nothing named fits everything.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    #[serde(default)]
    of: Vec<Shape>,
    #[serde(default)]
    stuff: Vec<Stuff>,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stone {
    stuff: Vec<Stuff>,
    cut: Cut,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    things: Vec<(Shape, String)>,
    forms: Vec<Line>,
    touches: Vec<Line>,
    praise_fine: Vec<String>,
    praise_masterly: Vec<String>,
    praise_peerless: Vec<String>,
    main_cuts: Vec<String>,
    main_settings: Vec<String>,
    stones: Vec<Stone>,
    cuts_hard: Vec<String>,
    cuts_soft: Vec<String>,
    cuts_whole: Vec<String>,
    rows: Vec<Line>,
    holds: Vec<String>,
    inlays: Vec<Line>,
    trims: Vec<Line>,
    patterns: Vec<String>,
    places: Vec<Line>,
    ways: Vec<Line>,
    motifs: Vec<String>,
    figures: Vec<(String, String)>,
    beasts: Vec<String>,
    acts: Vec<String>,
    beast_acts: Vec<String>,
    settings: Vec<String>,
    moods: Vec<String>,
    history: Vec<(String, String)>,
    asides: Vec<String>,
    letters: Vec<String>,
    wear: Vec<String>,
    names: [String; 3],
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/craft.ron")).expect("data/text/craft.ron")
});

/// Mixes a number and some letters into a number (FNV-1a, then SplitMix).
fn mix(seed: u64, text: &str) -> u64 {
    let hash = text.bytes().fold(seed ^ 0xCBF2_9CE4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
    });
    Rng::new(hash).next_u64()
}

/// The making of one piece: what every choice about it follows from.
struct Hand {
    seed: u64,
    shape: Shape,
    stuff: Stuff,
}

impl Hand {
    /// The one of a list that suits the piece best in this place. Each entry
    /// is weighed by itself, so a line added to a list later leaves nearly
    /// every piece as it was.
    fn pick<'a, T>(
        &self,
        slot: &str,
        list: impl IntoIterator<Item = &'a T>,
        text: impl Fn(&'a T) -> &'a str,
    ) -> Option<&'a T> {
        let seed = mix(self.seed, slot);
        list.into_iter().max_by_key(|e| mix(seed, text(e)))
    }

    fn word<'a>(&self, slot: &str, list: &'a [String]) -> &'a str {
        self.pick(slot, list, |s| s).map_or("", |s| s)
    }

    fn line<'a>(&self, slot: &str, list: &'a [Line]) -> Option<&'a str> {
        let fits = |l: &&Line| {
            (l.of.is_empty() || l.of.contains(&self.shape))
                && (l.stuff.is_empty() || l.stuff.contains(&self.stuff))
        };
        self.pick(slot, list.iter().filter(fits), |l| &l.text)
            .map(|l| l.text.as_str())
    }

    /// So many times in a hundred.
    fn often(&self, slot: &str, percent: u64) -> bool {
        mix(self.seed, slot) % 100 < percent
    }

    /// Stones set in it: which, how they are cut, and where they sit.
    fn stones(&self, slot: &str, not: Option<&str>) -> Option<(String, &'static str)> {
        let w = &*WORDS;
        let fits = w
            .stones
            .iter()
            .filter(|s| s.stuff.contains(&self.stuff) && Some(s.text.as_str()) != not);
        let stone = self.pick(slot, fits, |s| &s.text)?;
        let cuts = match stone.cut {
            Cut::Hard => &w.cuts_hard,
            Cut::Soft => &w.cuts_soft,
            Cut::Whole => &w.cuts_whole,
        };
        let cut = self.word(&format!("{slot} cut"), cuts);
        let row = self.line(&format!("{slot} row"), &w.rows)?;
        Some((format!("{} {cut}, {row}", stone.text), &stone.text))
    }

    /// A picture, and what there is to say about it.
    fn picture(&self, slot: &str, scene: bool) -> Option<String> {
        let w = &*WORDS;
        let at = |part: &str| format!("{slot} {part}");
        let place = self.line(&at("place"), &w.places)?;
        let way = self.line(&at("way"), &w.ways)?;
        if !scene {
            let motif = self.word(&at("motif"), &w.motifs);
            return Some(format!("{place} {motif}, {way}."));
        }
        if self.often(&at("past"), 55) {
            let (shown, recalls) = self.pick(&at("history"), &w.history, |h| &h.0)?;
            let mut out = format!("{place} a picture {way}: {shown}. {recalls}");
            if self.often(&at("aside?"), 35) {
                out.push(' ');
                out.push_str(self.word(&at("aside"), &w.asides));
            }
            return Some(out);
        }
        let (who, short) = self.pick(&at("who"), &w.figures, |f| &f.0)?;
        let (act, whom) = if self.often(&at("beast?"), 40) {
            (
                self.word(&at("beast act"), &w.beast_acts),
                self.word(&at("beast"), &w.beasts),
            )
        } else {
            let others = w.figures.iter().filter(|f| f.0 != *who);
            let other = self.pick(&at("whom"), others, |f| &f.0)?;
            (self.word(&at("act"), &w.acts), other.0.as_str())
        };
        let setting = self.word(&at("setting"), &w.settings);
        let mood = self.word(&at("mood"), &w.moods);
        Some(format!(
            "{place} a picture {way}: {who} {act} {whom} {setting}. {} {mood}.",
            sentence(short)
        ))
    }
}

/// With a capital at the front.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// Whether things of this kind are made well or badly.
pub(crate) fn is_crafted(kind: ItemKind) -> bool {
    Shape::of(kind).is_some()
}

/// An amphora's liquid takes the first two bits, below the grade.
const LIQUID_BITS: u32 = 2;
/// The first bit of an urn's number says that somebody is in it. One with
/// nobody in it leaves it clear.
const URN_BITS: u32 = 1;
const GRADE_BITS: u32 = 3;
/// The bits of the seed: with the liquid under it an amphora's still lies
/// below the marks of an eternal flame (`arcane_rites.rs`).
const SEED_MASK: u32 = (1 << 26) - 1;

impl Item {
    /// What liquid is in it, for an amphora, and what is left for others.
    pub(crate) fn liquid_tag(&self) -> u32 {
        if self.kind == ItemKind::Amphora && !self.eternal() {
            self.fuel & ((1 << LIQUID_BITS) - 1)
        } else {
            self.fuel
        }
    }

    /// Fills or empties it. What is painted on an amphora stays.
    pub(crate) fn set_liquid_tag(&mut self, tag: u32) {
        self.fuel = if self.kind == ItemKind::Amphora && !self.eternal() {
            (self.fuel >> LIQUID_BITS << LIQUID_BITS) | tag
        } else {
            tag
        };
    }

    /// How well it is made, and the seed of its looks. `None` for what has
    /// no such thing: gear, things of an older save, and the named pieces of
    /// the hand-made tombs, which have a history instead.
    fn craft(&self) -> Option<(Grade, u32)> {
        if !is_crafted(self.kind) || self.eternal() || self.piece.is_some() {
            return None;
        }
        // An urn lifted from its grave keeps the number of whoever is in it
        // (`remains.rs`), and was painted for them.
        if let (ItemKind::Urn, Some(dead)) = (self.kind, self.dead()) {
            let mut dice = Rng::new(u64::from(dead.lasting()));
            // All urns are of clay, which comes first.
            let grade = if dice.percent(rules().bare[0]) {
                Grade::Bare
            } else {
                Grade::Simple
            };
            return Some((grade, dice.next_u64() as u32 & SEED_MASK));
        }
        let bits = match self.kind {
            ItemKind::Amphora => self.fuel >> LIQUID_BITS,
            ItemKind::Urn => self.fuel >> URN_BITS,
            _ => self.fuel,
        };
        let grade = (bits & ((1 << GRADE_BITS) - 1)).checked_sub(1)?;
        Some((*Grade::ALL.get(grade as usize)?, bits >> GRADE_BITS))
    }

    /// How well it is made.
    pub fn grade(&self) -> Option<Grade> {
        self.craft().map(|(grade, _)| grade)
    }

    pub(crate) fn set_craft(&mut self, grade: Grade, seed: u32) {
        if !is_crafted(self.kind) || self.eternal() {
            return;
        }
        let bits = (seed & SEED_MASK) << GRADE_BITS | (grade as u32 + 1);
        self.fuel = match self.kind {
            ItemKind::Amphora => bits << LIQUID_BITS | self.liquid_tag(),
            ItemKind::Urn => bits << URN_BITS,
            _ => bits,
        };
    }

    /// What the work does to its price, in tenths. A storied piece is priced
    /// for its story.
    pub(crate) fn craft_price_x10(&self) -> u32 {
        match self.grade() {
            Some(grade) if !self.notable => grade.price_x10(),
            _ => 10,
        }
    }

    /// The word before its name, for the better pieces.
    pub(crate) fn craft_name(&self) -> Option<&'static str> {
        if self.notable {
            return None;
        }
        let better = (self.grade()? as usize).checked_sub(Grade::Fine as usize)?;
        WORDS.names.get(better).map(|s| s.as_str())
    }

    /// What there is to see on it, a paragraph at a time: how it is made,
    /// what it is set with, what is pictured. Nothing for a bare thing.
    pub fn craft_words(&self) -> Option<Vec<String>> {
        let (grade, seed) = self.craft()?;
        if grade == Grade::Bare {
            return None;
        }
        let w = &*WORDS;
        let hand = Hand {
            seed: u64::from(seed),
            shape: Shape::of(self.kind)?,
            stuff: Stuff::of(self.kind, self.make),
        };
        let thing = w
            .things
            .iter()
            .find(|(s, _)| *s == hand.shape)
            .map_or("", |(_, name)| name);
        let gem = match self.gem.filter(|_| self.identified) {
            Some(gem) => gem.name(),
            None => "stone",
        };
        let fill = |lines: Vec<String>| {
            let text = lines.join(" ");
            let text = text
                .replace("{thing}", thing)
                .replace("{stuff}", hand.stuff.name())
                .replace("{gem}", gem);
            crate::text::fill(&text)
        };

        // The shape of it, and how good the work is.
        let mut made: Vec<String> = Vec::new();
        made.extend(hand.line("form", &w.forms).map(str::to_string));
        match grade {
            Grade::Fine => made.push(hand.word("praise", &w.praise_fine).to_string()),
            Grade::Masterly => made.push(hand.word("praise", &w.praise_masterly).to_string()),
            Grade::Peerless => made.push(hand.word("praise", &w.praise_peerless).to_string()),
            _ => {}
        }
        let better = grade >= Grade::Masterly;
        if grade == Grade::Simple {
            if hand.often("touch?", 45) {
                made.extend(hand.line("touch", &w.touches).map(str::to_string));
            }
        } else if better || hand.often("pattern?", 60) {
            made.push(hand.word("pattern", &w.patterns).to_string());
        }

        // The stones, and what else is worked into it.
        let mut set: Vec<String> = Vec::new();
        if matches!(self.kind, ItemKind::GemRing | ItemKind::GemNecklace) {
            let cut = hand.word("main cut", &w.main_cuts);
            set.push(format!(
                "{cut}{}",
                hand.word("main setting", &w.main_settings)
            ));
        }
        if better || grade == Grade::Fine && hand.often("stones?", 65) {
            if let Some((stones, which)) = hand.stones("stones", None) {
                set.push(format!("It is set with {stones}."));
                if grade == Grade::Peerless {
                    let more = hand.stones("more stones", Some(which));
                    set.extend(more.map(|(s, _)| format!("There is more: {s}.")));
                }
                if better || hand.often("hold?", 50) {
                    set.push(hand.word("hold", &w.holds).to_string());
                }
            }
        }
        if grade == Grade::Peerless || better && hand.often("inlay?", 70) {
            set.extend(hand.line("inlay", &w.inlays).map(str::to_string));
        }
        if grade == Grade::Peerless || better && hand.often("trim?", 40) {
            set.extend(hand.line("trim", &w.trims).map(str::to_string));
        }

        // What is pictured on it.
        let mut art: Vec<String> = Vec::new();
        let scene = |slot: &str| {
            let share = if hand.shape.broad() { 80 } else { 25 };
            hand.often(slot, share + if better { 15 } else { 0 })
        };
        if better || grade == Grade::Fine && hand.often("picture?", 75) {
            art.extend(hand.picture("picture", scene("scene?")));
        }
        if grade == Grade::Peerless {
            // A second, somewhere else on it.
            let first = art.first().cloned().unwrap_or_default();
            let place = hand.line("picture place", &w.places).unwrap_or("");
            let second = (0..8)
                .filter_map(|n| hand.picture(&format!("second {n}"), scene("second scene?")))
                .find(|p| !p.starts_with(place) && *p != first);
            art.extend(second);
        }

        // What was written on it, and what time has done.
        if grade >= Grade::Fine {
            if hand.often("letters?", if better { 60 } else { 25 }) {
                art.push(hand.word("letters", &w.letters).to_string());
            }
            if hand.often("wear?", 40) {
                art.push(hand.word("wear", &w.wear).to_string());
            }
        }

        let parts = [made, set, art];
        Some(
            parts
                .into_iter()
                .filter(|p| !p.is_empty())
                .map(fill)
                .collect(),
        )
    }
}

impl World {
    /// Settles how a thing just made looks: as well made as was paid for, or
    /// as plain as its like mostly are. Moves on none of the world's dice.
    pub(crate) fn settle_craft(&mut self, id: ItemId, paid: Option<Grade>) {
        let item = &self.items[id.0 as usize];
        if !is_crafted(item.kind) {
            return;
        }
        let mut dice = Rng::new(
            self.rng.clone().next_u64()
                ^ self.play_rng.clone().next_u64().rotate_left(17)
                ^ u64::from(id.0) << 40,
        );
        let bare = match Stuff::of(item.kind, item.make) {
            Stuff::Clay | Stuff::Copper => rules().bare[0],
            Stuff::Bronze => rules().bare[1],
            Stuff::Silver => rules().bare[2],
            Stuff::Gold | Stuff::Ivory | Stuff::Linen => rules().bare[3],
        };
        // A set stone is always worth a word, and so is a piece of note.
        let plain = if item.gem.is_none() && dice.percent(bare) {
            Grade::Bare
        } else {
            Grade::Simple
        };
        let mut grade = paid.unwrap_or(plain);
        if item.notable {
            let better = if dice.percent(50) {
                Grade::Fine
            } else {
                Grade::Masterly
            };
            grade = grade.max(better);
        }
        let seed = dice.next_u64() as u32;
        self.items[id.0 as usize].set_craft(grade, seed);
    }

    /// What marks one tomb from another: a mound with all that is under it,
    /// a room of the maze, or else the spot itself.
    pub(crate) fn tomb_mark(&self, at: GridPos) -> u64 {
        use crate::field::SURFACE;
        let zone = self.zone_at(at);
        if (at.level == SURFACE || self.is_crypt_level(at.level)) && zone > 0 {
            return 1 << 60 | u64::from(zone);
        }
        let corner = self
            .rooms
            .iter()
            .find(|r| r.holds(at))
            .map_or((at.x, at.y), |r| (r.rect.0, r.rect.1));
        2 << 60 | (at.level as u64) << 40 | (corner.0 as u64) << 20 | corner.1 as u64
    }

    /// Percent of the usual worth of a roll for the graves at a place.
    pub(crate) fn worth_of_rolls(&self, at: GridPos, tier: u8) -> u32 {
        let fortune = self.fortune_at(at);
        if self.under_a_cairn(at) {
            fortune.under_cairns()
        } else if tier <= 1 && self.burial_profile_at(at).is_some() {
            fortune.in_shallows()
        } else {
            fortune.percent()
        }
    }

    /// The budget the tomb at a place was given. It follows from where the
    /// tombs of the field lie, so it is the same whenever it is asked for
    /// and is kept nowhere.
    pub fn fortune_at(&self, at: GridPos) -> Fortune {
        let field = self.mounds.iter().fold(0u64, |h, (p, _)| {
            Rng::new(h ^ (p.x as u64) << 32 ^ p.y as u64).next_u64()
        });
        let mut rng = Rng::new(field ^ self.tomb_mark(at));
        let mut draw = || Fortune::of(rng.next_u64());
        match self.burial_profile_at(at) {
            Some(profile) => profile.given(draw),
            None => draw(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::{GemKind, ItemLocation};
    use crate::liquids::Liquid;
    use crate::loot::Find;

    const CRAFTED: [ItemKind; 37] = [
        ItemKind::Ring,
        ItemKind::GemRing,
        ItemKind::Necklace,
        ItemKind::GemNecklace,
        ItemKind::Torc,
        ItemKind::Brooch,
        ItemKind::ArmRing,
        ItemKind::Chalice,
        ItemKind::Goblet,
        ItemKind::DrinkingHorn,
        ItemKind::Plate,
        ItemKind::Bowl,
        ItemKind::Amphora,
        ItemKind::Figurine,
        ItemKind::BurialMask,
        ItemKind::OrganJar,
        ItemKind::Urn,
        ItemKind::Earrings,
        ItemKind::Earring,
        ItemKind::Hairpin,
        ItemKind::Circlet,
        ItemKind::BeltBuckle,
        ItemKind::CloakChain,
        ItemKind::SealRing,
        ItemKind::WideCuff,
        ItemKind::Anklet,
        ItemKind::CollarPlate,
        ItemKind::ScabbardFittings,
        ItemKind::IvoryComb,
        ItemKind::BronzeMirror,
        ItemKind::CandleHolder,
        ItemKind::IncenseBurner,
        ItemKind::HandBell,
        ItemKind::GraveCloth,
        ItemKind::SmallGod,
        ItemKind::IvoryBox,
        ItemKind::LiddedJar,
    ];

    fn made(kind: ItemKind, make: Make, grade: Grade, seed: u32) -> Item {
        let mut item = Item::blank(kind);
        item.make = kind.has_make().then_some(make);
        if matches!(kind, ItemKind::GemRing | ItemKind::GemNecklace) {
            item.gem = Some(GemKind::Garnet);
        }
        item.set_craft(grade, seed);
        item
    }

    #[test]
    fn every_kind_in_every_stuff_has_words_for_every_grade() {
        for kind in CRAFTED {
            assert!(is_crafted(kind), "{kind:?}");
            for make in Make::ALL {
                for grade in Grade::ALL {
                    for seed in 0..40 {
                        let item = made(kind, make, grade, seed * 7919);
                        assert_eq!(item.grade(), Some(grade));
                        let words = item.craft_words();
                        if grade == Grade::Bare {
                            assert_eq!(words, None);
                            continue;
                        }
                        let words = words.unwrap();
                        let text = words.join("\n");
                        assert!(!text.contains(['{', '}', '[', ']']), "{text}");
                        assert!(!text.contains("  ") && !text.contains(".."), "{text}");
                        for part in &words {
                            assert!(part.ends_with(['.', '!', '?']), "{part}");
                        }
                        if grade >= Grade::Masterly {
                            assert_eq!(words.len(), 3, "{kind:?} {make:?}: {text}");
                        }
                        // The card has to hold it.
                        assert!(text.len() < 1_500, "{} letters: {text}", text.len());
                    }
                }
            }
        }
        // Prints a few to read, with --nocapture.
        for (n, kind) in CRAFTED.into_iter().enumerate() {
            let make = Make::ALL[(n + 2) % 4];
            let item = made(kind, make, Grade::ALL[2 + n % 3], n as u32 * 104_729 + 5);
            eprintln!(
                "{}\n{}\n",
                item.display_name(),
                item.craft_words().unwrap().join("\n")
            );
        }
    }

    #[test]
    fn every_line_is_fit_to_print() {
        let w = &*WORDS;
        let lines = [&w.forms, &w.touches, &w.inlays, &w.trims];
        let whole = lines
            .into_iter()
            .flatten()
            .map(|l| &l.text)
            .chain(&w.praise_fine)
            .chain(&w.praise_masterly)
            .chain(&w.praise_peerless)
            .chain(&w.holds)
            .chain(&w.patterns)
            .chain(&w.asides)
            .chain(&w.letters)
            .chain(&w.wear)
            .chain(w.history.iter().map(|h| &h.1));
        for line in whole {
            assert!(line.ends_with('.'), "{line}");
            assert_eq!(sentence(line), *line);
        }
        // Parts of a line have no stop of their own.
        let parts = [
            &w.motifs,
            &w.beasts,
            &w.acts,
            &w.beast_acts,
            &w.settings,
            &w.moods,
            &w.cuts_hard,
            &w.cuts_soft,
            &w.cuts_whole,
        ];
        for part in parts
            .into_iter()
            .flatten()
            .chain(w.history.iter().map(|h| &h.0))
        {
            assert!(!part.ends_with('.'), "{part}");
        }
        // Every name in brackets is one the setting has.
        for (shown, recalls) in &w.history {
            assert!(!crate::text::fill(&format!("{shown}{recalls}")).contains('['));
        }
    }

    #[test]
    fn no_two_are_alike_and_each_stays_as_it_is() {
        let of = |seed| {
            made(ItemKind::Chalice, Make::Silver, Grade::Masterly, seed)
                .craft_words()
                .unwrap()
        };
        let mut seen: Vec<Vec<String>> = (0..300).map(of).collect();
        assert_eq!(seen[7], of(7));
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 300);
    }

    #[test]
    fn a_stone_nobody_has_named_is_not_named() {
        let mut ring = made(ItemKind::GemRing, Make::Gold, Grade::Simple, 11);
        assert!(ring.craft_words().unwrap().join(" ").contains("garnet"));
        ring.identified = false;
        let text = ring.craft_words().unwrap().join(" ");
        assert!(
            text.contains("The stone ") && !text.contains("garnet"),
            "{text}"
        );
    }

    #[test]
    fn work_raises_the_price_of_the_metal_and_not_of_the_stone() {
        let of = |grade| made(ItemKind::GemRing, Make::Gold, grade, 3).value();
        let garnet = GemKind::Garnet.price() * 10;
        assert_eq!(of(Grade::Bare), of(Grade::Simple));
        assert_eq!(
            of(Grade::Peerless) - garnet,
            (of(Grade::Simple) - garnet) * Grade::Peerless.price_x10() / 10
        );
        let mut storied = made(ItemKind::Torc, Make::Gold, Grade::Masterly, 3);
        assert_eq!(storied.display_name(), "masterly gold torc");
        let plain = made(ItemKind::Torc, Make::Gold, Grade::Simple, 3).value();
        storied.notable = true;
        assert_eq!(storied.value(), plain * 3);
        assert_eq!(storied.display_name(), "storied gold torc");
    }

    #[test]
    fn an_urn_is_painted_for_whoever_is_in_it_and_an_empty_one_holds_nobody() {
        let mut empty = Item::blank(ItemKind::Urn);
        for grade in Grade::ALL {
            for seed in 0..50 {
                empty.set_craft(grade, seed);
                assert_eq!(empty.craft(), Some((grade, seed)));
                assert_eq!(empty.dead(), None, "nobody was ever in it");
            }
        }
        let mut full = Item::blank(ItemKind::Urn);
        full.fuel = crate::remains::Dead::named(crate::remains::Named::Hedda).code();
        let painted = full.craft();
        assert!(painted.is_some() && full.dead().is_some());
        // Saying who they were does not repaint it.
        full.fuel |= 1 << 3;
        assert_eq!(full.craft(), painted);
    }

    #[test]
    fn an_amphora_keeps_its_painting_whatever_is_in_it() {
        let mut jar = made(ItemKind::Amphora, Make::Copper, Grade::Masterly, u32::MAX);
        let painted = jar.craft_words();
        assert!(!jar.eternal());
        for liquid in [Liquid::Oil, Liquid::Blood, Liquid::Water] {
            jar.set_liquid_tag(liquid as u32);
            assert_eq!(Liquid::in_amphora(&jar), Some(liquid));
            assert_eq!(jar.craft_words(), painted);
        }
        jar.set_liquid_tag(0);
        assert_eq!(Liquid::in_amphora(&jar), None);
        // One of an older save has only its liquid.
        let mut old = Item::blank(ItemKind::Amphora);
        old.fuel = Liquid::Oil as u32;
        assert_eq!(old.grade(), None);
        assert_eq!(Liquid::in_amphora(&old), Some(Liquid::Oil));
    }

    #[test]
    fn most_copper_rings_have_nothing_to_say_and_laying_them_moves_no_dice() {
        let mut w = World::empty(8);
        let at = ItemLocation::Ground(GridPos::new(0, 3, 3));
        let dice = (w.rng.clone(), w.play_rng.clone());
        let mut bare = 0;
        for _ in 0..200 {
            let id = w.put(Find::made(ItemKind::Ring, Make::Copper), at).unwrap();
            let ring = w.item(id);
            assert!(ring.grade().unwrap() <= Grade::Simple);
            bare += u32::from(ring.craft_words().is_none());
        }
        assert!((140..180).contains(&bare), "{bare} of 200");
        for _ in 0..50 {
            let id = w.put(Find::made(ItemKind::Ring, Make::Gold), at).unwrap();
            assert!(w.item(id).craft_words().is_some());
        }
        assert_eq!(dice, (w.rng.clone(), w.play_rng.clone()));
    }

    #[test]
    fn tombs_differ_in_what_they_were_given() {
        let all: u32 = rules().fortunes.iter().map(|g| g.share).sum();
        assert_eq!(all, 1_000);
        assert_eq!(rules().fortunes.len(), Fortune::ALL.len());
        let mut last = 0;
        for fortune in Fortune::ALL {
            assert!(fortune.percent() > last);
            last = fortune.percent();
        }
        let w = crate::field::generate(5, &Default::default());
        let mut poor = 0;
        for n in 0..w.mounds.len() {
            let at = w.mounds[n].0;
            let fortune = w.fortune_at(at);
            assert_eq!(fortune, w.fortune_at(at));
            poor += u32::from(fortune == Fortune::Poor);
        }
        assert!(poor > 0 && (poor as usize) < w.mounds.len() / 2);
    }
}
