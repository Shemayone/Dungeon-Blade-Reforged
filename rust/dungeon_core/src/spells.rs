//! Player spell repertoire, scrolls and books. Existing rites keep their own IDs.
use crate::{
    action::Action,
    background::Background,
    check::{self, Difficulty, Modifier},
    entity::{Item, ItemId, ItemKind},
    geom::GridPos,
    rite::{CastOutcome, Miscast, Price, RiteChoice, RiteId, RiteRow, Target},
    rules::{Attribute, Skill},
    world::{Event, World},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum School {
    Arcane,
    Blood,
    Necromancy,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Spell {
    WindBlow,
    FireHands,
    SpellShield,
    Mistform,
    WizardLightOrb,
    PhantomFootsteps,
    BlackFire,
    ChainLightning,
    WallOfForce,
    Telekinesis,
    BloodLance,
    SiphonLife,
    Ironblood,
    BloodMend,
    BorrowedStrength,
    BloodMemory,
    BoilingBlood,
    CrimsonEruption,
    BloodMirror,
    RedSight,
    GraspOfTheGrave,
    ShroudOfTheDead,
    RaiseDead,
    AssembleUndead,
    SpeakWithTheDead,
    BorrowedEyes,
    DeathKnell,
    CorpseExplosion,
    LastService,
    Pallbearers,
    /// Radnar's two, learned by mouth (`elven.rs`).
    LeaveNoMark,
    TheWayWeCame,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Aim {
    pub at: GridPos,
    pub to: Option<GridPos>,
    pub option: u8,
}
impl Aim {
    pub fn new(at: GridPos) -> Self {
        Self {
            at,
            to: None,
            option: 0,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    Normal,
    Critical,
    Reversed,
    Doubled,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Magic {
    pub(crate) arcane: crate::arcane::Arcane,
    pub(crate) blood: crate::blood::Blood,
    pub(crate) necro: crate::necro::Necro,
    pub(crate) liquids: crate::liquids::Liquids,
    ratings: [u8; 3],
    learned: Vec<Spell>,
    tried: Vec<(ItemId, Spell, u32)>,
}
#[derive(Deserialize)]
pub struct SpellDef {
    pub spell: Spell,
    pub school: School,
    pub range: u32,
    pub turns: u32,
    pub target: i32,
    pub prices: Vec<Price>,
    pub advanced: bool,
    pub starter: bool,
}
#[derive(Deserialize)]
struct Rules {
    initial: u8,
    minimum: u8,
    advanced: u8,
    study_turns: u32,
    unlit: i32,
    list: Vec<SpellDef>,
}
#[derive(Deserialize)]
struct Text {
    schools: [String; 3],
    spells: HashMap<Spell, (String, String)>,
    options: HashMap<Spell, Vec<String>>,
    lines: HashMap<String, String>,
}
static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rules: Rules = ron::from_str(include_str!("../../../data/spells.ron")).expect("spells.ron");
    assert_eq!(rules.list.len(), Spell::ALL.len());
    for (s, row) in Spell::ALL.iter().zip(&rules.list) {
        assert_eq!(*s, row.spell);
    }
    rules
});
static WORDS: LazyLock<Text> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/spells.ron")).expect("text/spells.ron")
});
pub fn line(k: &str) -> &'static str {
    &WORDS.lines[k]
}
/// The school rating the advanced spells ask for.
pub fn advanced_rating() -> u8 {
    RULES.advanced
}
fn named(k: &str, n: impl ToString) -> String {
    line(k).replace("{n}", &n.to_string())
}
fn say(e: &mut Vec<Event>, msg: impl Into<String>) {
    e.push(Event::Message(msg.into()))
}

impl School {
    pub const ALL: [School; 3] = [Self::Arcane, Self::Blood, Self::Necromancy];
    pub fn name(self) -> &'static str {
        &WORDS.schools[self as usize]
    }
    pub fn attribute(self) -> Attribute {
        if self == Self::Blood {
            Attribute::Willpower
        } else {
            Attribute::Wisdom
        }
    }
    pub fn book(self) -> ItemKind {
        match self {
            Self::Arcane => ItemKind::ArcaneSpellbook,
            Self::Blood => ItemKind::BloodSpellbook,
            Self::Necromancy => ItemKind::NecromancySpellbook,
        }
    }
    /// The trade that starts out in it.
    pub fn background(self) -> Background {
        match self {
            Self::Arcane => Background::Mage,
            Self::Blood => Background::Sorcerer,
            Self::Necromancy => Background::Necromancer,
        }
    }
}
impl RiteId {
    /// A rite's school describes its tradition. Old rites keep their Witchcraft roll.
    pub fn school(self) -> School {
        use RiteId::*;
        match self {
            CorpseLight | WardTheThreshold | Unseal | BlackFire | SeverTheThread => School::Arcane,
            BloodMend | RedSight | BloodRite | BorrowedStrength => School::Blood,
            SpeakWithTheDead | StillTheRestless | BindAWhisperer | BindTheRisen | GraveSight
            | NameTheDead | CallTheBones | Shroud | TheLongSleep => School::Necromancy,
        }
    }
}
impl Spell {
    pub const ALL: [Spell; 32] = [
        Self::WindBlow,
        Self::FireHands,
        Self::SpellShield,
        Self::Mistform,
        Self::WizardLightOrb,
        Self::PhantomFootsteps,
        Self::BlackFire,
        Self::ChainLightning,
        Self::WallOfForce,
        Self::Telekinesis,
        Self::BloodLance,
        Self::SiphonLife,
        Self::Ironblood,
        Self::BloodMend,
        Self::BorrowedStrength,
        Self::BloodMemory,
        Self::BoilingBlood,
        Self::CrimsonEruption,
        Self::BloodMirror,
        Self::RedSight,
        Self::GraspOfTheGrave,
        Self::ShroudOfTheDead,
        Self::RaiseDead,
        Self::AssembleUndead,
        Self::SpeakWithTheDead,
        Self::BorrowedEyes,
        Self::DeathKnell,
        Self::CorpseExplosion,
        Self::LastService,
        Self::Pallbearers,
        Self::LeaveNoMark,
        Self::TheWayWeCame,
    ];
    pub fn def(self) -> &'static SpellDef {
        &RULES.list[self as usize]
    }
    /// Never written down: no book, sheet or trader has it.
    pub fn unwritten(self) -> bool {
        matches!(self, Self::LeaveNoMark | Self::TheWayWeCame)
    }
    pub fn name(self) -> &'static str {
        &WORDS.spells[&self].0
    }
    pub fn about(self) -> &'static str {
        &WORDS.spells[&self].1
    }
    pub fn options(self) -> &'static [String] {
        WORDS
            .options
            .get(&self)
            .map(Vec::as_slice)
            .unwrap_or_else(|| crate::necro::necro_options(self))
    }
    // Pick from eligible writing without advancing any simulation stream.
    pub fn on_scroll(id: ItemId, tier: u8) -> Self {
        let choices: Vec<_> = Self::ALL
            .into_iter()
            .filter(|s| *s != Self::RedSight && !s.unwritten())
            .filter(|s| !s.def().advanced || tier >= 3)
            .collect();
        let hash = id.0.wrapping_mul(2654435761);
        choices[((u64::from(hash) * choices.len() as u64) >> 32) as usize]
    }
    fn effect(self) -> RiteId {
        match self {
            Self::BloodMend => RiteId::BloodMend,
            Self::BorrowedStrength => RiteId::BorrowedStrength,
            Self::RedSight => RiteId::RedSight,
            Self::RaiseDead | Self::AssembleUndead | Self::Pallbearers => RiteId::CallTheBones,
            Self::SpeakWithTheDead => RiteId::SpeakWithTheDead,
            Self::WizardLightOrb => RiteId::CorpseLight,
            Self::ShroudOfTheDead | Self::Mistform | Self::LeaveNoMark | Self::TheWayWeCame => {
                RiteId::Shroud
            }
            Self::Ironblood
            | Self::BloodMirror
            | Self::SpellShield
            | Self::WallOfForce
            | Self::LastService => RiteId::WardTheThreshold,
            Self::BorrowedEyes | Self::BloodMemory => RiteId::GraveSight,
            _ => RiteId::BlackFire,
        }
    }
}
impl ItemKind {
    pub fn spell_text(self) -> bool {
        matches!(
            self,
            Self::SpellScroll
                | Self::ArcaneSpellbook
                | Self::BloodSpellbook
                | Self::NecromancySpellbook
        )
    }
}
impl Item {
    pub fn scroll_spell(&self) -> Option<Spell> {
        (self.kind == ItemKind::SpellScroll)
            .then(|| Spell::ALL.get(self.fuel as usize).copied())
            .flatten()
    }
    fn teaches(&self, s: Spell) -> bool {
        s != Spell::RedSight
            && !s.unwritten()
            && (self.kind == s.def().school.book() || self.scroll_spell() == Some(s))
    }
}

impl World {
    pub(crate) fn depart_magic(&mut self, necro: crate::necro::Necro) -> Magic {
        let mut m = Magic {
            necro,
            ratings: self.magic.ratings,
            learned: self.magic.learned.clone(),
            arcane: self.magic.arcane.clone(),
            blood: self.magic.blood.clone(),
            ..Magic::default()
        };
        m.arcane.wall.clear();
        m.arcane.wall_until = 0;
        m.arcane.wall_locked = 0;
        m.arcane.dark = None;
        m.arcane.footsteps = None;
        m.blood.leave_field();
        m
    }
    pub(crate) fn arrive_magic(&mut self, mut m: Magic) {
        m.liquids = std::mem::take(&mut self.magic.liquids);
        m.blood.restore_field(&mut self.magic.blood);
        self.magic = m;
    }
    pub(crate) fn start_school(&mut self, b: Option<Background>) {
        if b == Some(Background::Necromancer) {
            self.necro_starter();
        }
    }
    pub fn school_rating(&self, school: School) -> u8 {
        let base = if self.background == Some(school.background()) {
            RULES.initial
        } else {
            RULES.minimum
        };
        self.magic.ratings[school as usize].max(base)
    }
    pub fn knows_spell(&self, s: Spell) -> bool {
        let d = s.def();
        (d.starter && self.background == Some(d.school.background()))
            || self.magic.learned.contains(&s)
            || match s {
                Spell::RedSight => self.legacy_spell_lesson(RiteId::RedSight),
                Spell::BlackFire => self.legacy_spell_lesson(RiteId::BlackFire),
                Spell::SpeakWithTheDead => self.legacy_spell_lesson(RiteId::SpeakWithTheDead),
                Spell::BloodMend => self.legacy_spell_lesson(RiteId::BloodMend),
                Spell::BorrowedStrength => self.legacy_spell_lesson(RiteId::BorrowedStrength),
                _ => false,
            }
    }
    /// Learned by mouth, with nothing to read or roll.
    pub(crate) fn learn_spell(&mut self, s: Spell) {
        if !self.magic.learned.contains(&s) {
            self.magic.learned.push(s);
        }
    }
    fn training_cost(&self, s: School) -> u32 {
        let r = self.school_rating(s);
        (crate::rules::skill_total_cost(r + 1) - crate::rules::skill_total_cost(r)) as u32
    }
    pub(crate) fn train_school(&mut self, s: School, e: &mut Vec<Event>) -> u32 {
        let r = self.school_rating(s);
        let cost = self.training_cost(s);
        if !self.at_camp() || r >= crate::rules::MAX_RATING || self.camp.points < cost {
            say(e, named("training", cost));
            return 0;
        }
        self.camp.points -= cost;
        self.magic.ratings[s as usize] = r + 1;
        say(e, named("trained", s.name()));
        0
    }
    fn required_rank(&self, s: Spell) -> Option<String> {
        (s.def().advanced && self.school_rating(s.def().school) < RULES.advanced)
            .then(|| named("advanced", RULES.advanced))
    }
    fn study_refusal(&self, id: ItemId, s: Spell) -> Option<String> {
        if !self.carried_items().contains(&id) || !self.item(id).teaches(s) {
            return Some(line("missing").into());
        }
        if self.knows_spell(s) {
            return Some(line("known").into());
        }
        if self.hunted() {
            return Some(line("hunted").into());
        }
        if self.magic.tried.contains(&(id, s, self.camp.visit)) {
            return Some(line("tried").into());
        }
        self.required_rank(s)
    }
    pub(crate) fn study_spell(&mut self, id: ItemId, s: Spell, e: &mut Vec<Event>) -> u32 {
        if let Some(reason) = self.study_refusal(id, s) {
            say(e, reason);
            return 0;
        }
        let mut mods = vec![];
        if !self.has_light_to_read() {
            mods.push(Modifier::new(line("dark"), RULES.unlit));
        }
        let ch = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &ch,
            Skill::Lore,
            if s.def().advanced {
                Difficulty::Hard
            } else {
                Difficulty::Standard
            },
            mods,
        );
        let (success, fumble) = (result.success, result.fumble);
        let mut cast = self.cast_snapshot(s.effect(), Target::Nothing);
        cast.spell = Some(s);
        e.push(Event::Check(result));
        let lost = (success || fumble) && self.item(id).kind == ItemKind::SpellScroll;
        cast.outcome = if success {
            self.magic.learned.push(s);
            say(e, named("learned", s.name()));
            CastOutcome::Learned
        } else {
            self.magic
                .tried
                .retain(|(_, _, visit)| *visit == self.camp.visit);
            if !lost {
                self.magic.tried.push((id, s, self.camp.visit));
            }
            say(e, line("fail"));
            if lost {
                CastOutcome::LostScroll
            } else {
                CastOutcome::KeptScroll
            }
        };
        if lost {
            self.destroy_item(id);
            say(e, line("ash"));
        }
        e.push(Event::Cast(Box::new(cast)));
        RULES.study_turns * 100
    }
    fn spell_prices(&self, s: Spell, option: u8) -> Vec<Price> {
        let mut prices = s.def().prices.clone();
        if s == Spell::AssembleUndead && self.necro_rebuilding() {
            prices.clear();
        }
        if s == Spell::CrimsonEruption && option == 1 {
            prices.push(Price::Blood);
        }
        if s == Spell::RedSight && !self.magic.blood.marked {
            prices.push(Price::Mark(1));
        }
        prices
    }
    fn cast_bar(&self, s: Spell, option: u8, scroll: Option<ItemId>) -> Option<String> {
        if let Some(id) = scroll {
            if !self.carried_items().contains(&id)
                || self.item(id).scroll_spell() != Some(s)
                || s == Spell::RedSight
            {
                return Some(line("missing").into());
            }
        } else if !self.knows_spell(s) {
            return Some(line("unknown").into());
        }
        if self.player().health.is_down() && s != Spell::BloodMend {
            return Some(line("drained").into());
        }
        if let Some(reason) = self.required_rank(s) {
            return Some(reason);
        }
        if option as usize >= s.options().len().max(1) {
            return Some(line("option").into());
        }
        for p in self.spell_prices(s, option) {
            if let Price::Offering(per) = p {
                if self
                    .offering_goods(per * self.tier_here() as u32 * 10)
                    .is_none()
                {
                    return Some(line("price").into());
                }
            }
        }
        None
    }
    pub fn spell_target(&self, s: Spell, a: Aim) -> Result<(), String> {
        let from = self.player().pos;
        let valid =
            |p: GridPos| p.level == from.level && self.levels[p.level].cell(p.x, p.y).is_some();
        if !valid(a.at) || from.distance(a.at) > s.def().range || a.to.is_some_and(|p| !valid(p)) {
            return Err(line("range").into());
        }
        if (s == Spell::Telekinesis && (a.option == 1) != a.to.is_some())
            || (a.to.is_some() && !matches!(s, Spell::Telekinesis | Spell::PhantomFootsteps))
        {
            return Err(line("option").into());
        }
        if from != a.at
            && s != Spell::BorrowedEyes
            && (!self.is_visible(a.at) || self.barrier_between(from, a.at))
        {
            return Err(line("sight").into());
        }
        match s.def().school {
            School::Arcane => self.arcane_valid(s, a),
            School::Blood => self.blood_valid(s, a),
            School::Necromancy => self.necro_valid(s, a),
        }
    }
    pub fn spell_area(&self, s: Spell, a: Aim) -> Vec<GridPos> {
        if a.at.level != self.player().pos.level
            || self.levels[a.at.level].cell(a.at.x, a.at.y).is_none()
        {
            return vec![];
        }
        match s.def().school {
            School::Arcane => self.arcane_area(s, a),
            School::Blood => self.blood_area(s, a),
            School::Necromancy => self.necro_area(s, a),
        }
    }
    fn spell_roll(&mut self, school: School, target: i32) -> check::CheckResult {
        let mut ch = self.player().character.clone();
        let attr = school.attribute();
        let mut mods = vec![];
        if attr == Attribute::Willpower && ch.fear() == 1 {
            mods.push(Modifier::new(line("shaken"), -1));
        }
        // Reuse Witchcraft's standing modifiers and support without changing the saved character.
        ch.force_attribute(Attribute::Wisdom, ch.attribute(attr));
        ch.set_skill(Skill::Witchcraft, self.school_rating(school), i32::MAX);
        let mut result =
            check::check_against(&mut self.play_rng, &ch, Skill::Witchcraft, target, mods);
        result.school = Some(school);
        result.attribute = attr;
        result
    }
    fn pay_spell(
        &mut self,
        prices: &[Price],
        rating: u8,
        half: bool,
        e: &mut Vec<Event>,
        paid: &mut Vec<Price>,
    ) {
        for &p in prices {
            let p = if rating >= 6 {
                self.trade_price(p, e)
            } else {
                p
            };
            self.take_price(p, half, RiteChoice::None, e, paid);
        }
    }
    pub(crate) fn perform_spell(
        &mut self,
        s: Spell,
        a: Aim,
        scroll: Option<ItemId>,
        e: &mut Vec<Event>,
    ) -> u32 {
        if let Some(reason) = self
            .cast_bar(s, a.option, scroll)
            .or_else(|| self.spell_target(s, a).err())
        {
            say(e, reason);
            return 0;
        }
        let d = s.def();
        let rating = self.school_rating(d.school);
        let here = self.player().pos;
        let target = if s == Spell::BlackFire {
            self.black_fire_target(a.at)
                .and_then(|id| self.combat_stats(id))
                .map_or(10, |t| t.defence)
        } else {
            d.target
        };
        let subject = if s == Spell::BlackFire {
            self.black_fire_target(a.at)
        } else {
            self.actor_at(a.at)
                .filter(|id| *id != crate::actor::ActorId::PLAYER)
        };
        let mut cast = self.cast_snapshot(s.effect(), subject.map_or(Target::Nothing, Target::Foe));
        cast.spell = Some(s);
        cast.to = cast.subject.map_or(a.at, |c| c.at);
        if let Some(id) = scroll {
            self.destroy_item(id);
            say(e, line("ash"));
        }
        let result = self.spell_roll(d.school, target);
        let (success, critical, fumble, degrees) = (
            result.success,
            result.critical,
            result.fumble,
            result.degrees,
        );
        let area = if d.school == School::Arcane && critical {
            self.arcane_effect_area(s, a, Power::Critical)
        } else {
            self.spell_area(s, a)
        };
        cast.area = area.into_iter().filter(|p| self.is_visible(*p)).collect();
        say(e, named("attempt", s.name()));
        crate::noise::cue(e, crate::noise::Sound::RiteCast, here);
        e.push(Event::Check(result));
        let prices = self.spell_prices(s, a.option);
        let pool = self.blood_bonus(a.at);
        if s == Spell::CrimsonEruption {
            self.consume_blood(a.at);
        }
        let spared =
            !success && !fumble && d.target == Difficulty::Standard.target() && rating >= 4;
        if spared {
            say(e, crate::perk::words().say("steady_rite", &[]));
        } else {
            self.pay_spell(&prices, rating, critical, e, &mut cast.prices);
            if s == Spell::RedSight {
                self.magic.blood.marked = true;
            }
        }
        let mut power = None;
        if self.over.is_none() {
            if success {
                cast.outcome = if critical {
                    CastOutcome::Critical
                } else {
                    CastOutcome::Success
                };
                power = Some(if critical {
                    Power::Critical
                } else {
                    Power::Normal
                });
            } else if fumble {
                let what = Miscast::from_d6(self.play_rng.range(1, 6) as u32);
                cast.outcome = CastOutcome::Miscast(what);
                match what {
                    Miscast::PriceTwice => {
                        say(e, line("twice"));
                        self.pay_spell(&prices, rating, false, e, &mut cast.prices);
                    }
                    Miscast::Reversed => {
                        say(e, line("reverse"));
                        power = Some(Power::Reversed);
                    }
                    Miscast::DoubleAndAged => {
                        self.spell_age(e);
                        power = Some(Power::Doubled);
                    }
                    _ => self.miscast(
                        what,
                        s.effect(),
                        Target::Nothing,
                        RiteChoice::None,
                        e,
                        &mut cast.prices,
                    ),
                }
            } else {
                cast.outcome = CastOutcome::Failed;
                say(e, line("fail"));
            }
            if !success {
                crate::noise::cue(e, crate::noise::Sound::RiteFail, here);
            }
        }
        if let Some(p) = power {
            match d.school {
                School::Arcane => self.arcane_cast(s, a, p, degrees, e),
                School::Blood => self.blood_cast(s, a, p, pool.unwrap_or_default(), e),
                School::Necromancy => self.necro_cast(s, a, p, e),
            }
        }
        if let Some(who) = cast.subject {
            let actor = self.actor(who.id);
            cast.hits_after = actor.hits_taken;
            cast.fell = !actor.alive;
        }
        e.push(Event::Cast(Box::new(cast)));
        d.turns * 100
    }
    fn spell_rows(&self, s: Spell, scroll: Option<ItemId>, rows: &mut Vec<RiteRow>) {
        let d = s.def();
        let rank = self.school_rating(d.school);
        let base = if scroll.is_some() {
            named("read", s.name())
        } else {
            s.name().to_owned()
        };
        let diff = if d.target == 0 {
            line("defence").to_owned()
        } else {
            d.target.to_string()
        };
        for i in 0..s.options().len().max(1) {
            let label = s
                .options()
                .get(i)
                .map_or_else(|| base.clone(), |text| format!("{base} · {text}"));
            let mut a = Aim::new(self.player().pos);
            a.option = i as u8;
            let bar = self.cast_bar(s, a.option, scroll);
            let prices = self
                .spell_prices(s, a.option)
                .into_iter()
                .map(|p| p.words(self.tier_here()))
                .collect::<Vec<_>>()
                .join(", ");
            let note = bar.clone().unwrap_or_else(|| {
                format!(
                    "{} {rank} · {} {} · {} {diff} · {}. {}",
                    d.school.name(),
                    d.school.attribute().name(),
                    self.player().character.attribute(d.school.attribute()),
                    line("difficulty"),
                    if prices.is_empty() {
                        line("rebuild")
                    } else {
                        &prices
                    },
                    s.about()
                )
            });
            rows.push(RiteRow {
                label,
                price: if d.turns == 1 {
                    line("one").into()
                } else {
                    named("read_time", d.turns)
                },
                note,
                live: bar.is_none(),
                act: Action::Spell(s, a, scroll),
            });
        }
    }
    pub fn magic_rows(&self) -> Vec<RiteRow> {
        self.magic_with(self.prepared_rows())
    }
    /// Playback of the original short rites for the historic practice encounters.
    pub fn legacy_magic_rows(&self) -> Vec<RiteRow> {
        self.magic_with(self.rite_rows())
    }
    fn magic_with(&self, mut rows: Vec<RiteRow>) -> Vec<RiteRow> {
        for row in &mut rows {
            if let Action::Rite(rite, _) = row.act {
                row.note = format!(
                    "{} · {} · {}",
                    rite.school().name(),
                    Skill::Witchcraft.name(),
                    row.note
                );
            }
        }
        for s in Spell::ALL {
            if self.knows_spell(s) {
                self.spell_rows(s, None, &mut rows);
            }
        }
        for (s, active) in [
            (Spell::Mistform, self.mistform()),
            (Spell::WallOfForce, self.arcane().wall_until > self.turn()),
            (Spell::WizardLightOrb, self.arcane().orb_until > self.turn()),
        ] {
            if active {
                rows.push(RiteRow {
                    label: named("dismiss", s.name()),
                    price: String::new(),
                    note: s.about().into(),
                    live: true,
                    act: Action::DismissArcane(s),
                });
            }
        }
        rows.extend(self.undead_rows());
        rows.extend(self.liquid_rows());
        for id in self.carried_items() {
            let item = self.item(id);
            if let Some(s) = item.scroll_spell() {
                self.spell_rows(s, Some(id), &mut rows);
            }
            if !item.kind.spell_text() {
                continue;
            }
            for s in Spell::ALL {
                if !item.teaches(s) || self.knows_spell(s) {
                    continue;
                }
                let bar = self.study_refusal(id, s);
                let note = bar
                    .clone()
                    .unwrap_or_else(|| format!("{} · {}", item.display_name(), s.about()));
                rows.push(RiteRow {
                    label: if item.kind == ItemKind::SpellScroll {
                        named("study_sheet", s.name())
                    } else {
                        named("study", s.name())
                    },
                    price: named("read_time", RULES.study_turns),
                    note,
                    live: bar.is_none(),
                    act: Action::StudySpell(id, s),
                });
            }
        }
        if self.at_camp() {
            for s in School::ALL {
                let rank = self.school_rating(s);
                if rank >= crate::rules::MAX_RATING {
                    continue;
                }
                let cost = self.training_cost(s);
                rows.push(RiteRow {
                    label: format!("{} {rank} → {}", named("train", s.name()), rank + 1),
                    price: cost.to_string(),
                    note: named("training", cost),
                    live: cost <= self.camp.points,
                    act: Action::TrainSchool(s),
                });
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{entity::ItemLocation, rng::Rng, save::Replay};
    fn world(b: Background) -> World {
        World::from_rows(
            &["########", "#......#", "#.@....#", "#......#", "########"],
            b,
            18,
        )
    }
    fn give(w: &mut World, k: ItemKind) -> ItemId {
        w.spawn_item(k, ItemLocation::Container(w.player_bag().unwrap()))
            .unwrap()
    }
    fn dice(w: &mut World, pair: (i32, i32)) {
        let seed = (0..10000)
            .find(|seed| {
                let mut r = Rng::new(*seed);
                (r.range(1, 6), r.range(1, 6)) == pair
            })
            .unwrap();
        w.play_rng = Rng::new(seed);
    }
    #[test]
    fn three_distinct_schools_have_six_basic_four_advanced_three_starters_and_every_sheet() {
        for school in School::ALL {
            let w = world(school.background());
            let spells = Spell::ALL
                .into_iter()
                .filter(|s| s.def().school == school && !s.unwritten())
                .collect::<Vec<_>>();
            assert_eq!(spells.len(), 10);
            assert_eq!(spells.iter().filter(|s| s.def().advanced).count(), 4);
            assert_eq!(spells.iter().filter(|s| w.knows_spell(**s)).count(), 3);
            assert_eq!(w.school_rating(school), 4);
            for s in spells {
                assert!(!s.name().is_empty() && !s.about().is_empty());
                assert_eq!(
                    (0..400).any(|i| Spell::on_scroll(ItemId(i), 3) == s),
                    s != Spell::RedSight
                );
                assert_eq!(
                    (0..400).any(|i| Spell::on_scroll(ItemId(i), 1) == s),
                    !s.def().advanced
                );
            }
        }
    }
    #[test]
    fn books_survive_success_and_fumbles_and_a_bad_page_does_not_lock_the_book() {
        let mut w = world(Background::Thief);
        let id = give(&mut w, School::Arcane.book());
        let study = Action::StudySpell(id, Spell::FireHands);
        dice(&mut w, (1, 1));
        w.perform(study);
        assert!(w.carried_items().contains(&id) && !w.knows_spell(Spell::FireHands));
        let turn = w.turn();
        w.perform(study);
        w.perform(Action::StudySpell(id, Spell::BloodLance));
        w.perform(Action::StudySpell(id, Spell::Telekinesis));
        assert_eq!(w.turn(), turn);
        dice(&mut w, (6, 6));
        w.perform(Action::StudySpell(id, Spell::WindBlow));
        assert!(w.knows_spell(Spell::WindBlow) && w.carried_items().contains(&id));
        w.camp.visit += 1;
        dice(&mut w, (6, 6));
        w.perform(study);
        assert!(w.knows_spell(Spell::FireHands));
    }
    #[test]
    fn scrolls_can_be_learned_or_cast_once_and_refusals_cost_nothing() {
        let mut w = world(Background::Thief);
        let id = give(&mut w, ItemKind::SpellScroll);
        w.items[id.0 as usize].fuel = Spell::FireHands as u32;
        let here = w.player().pos;
        let aim = Aim::new(here);
        let turn = w.turn();
        let before = w.player().dread;
        for a in [
            Action::Spell(Spell::WindBlow, aim, Some(id)),
            Action::Spell(Spell::FireHands, aim, Some(id)),
            Action::Spell(Spell::FireHands, Aim::new(here.offset(1, 0)), None),
        ] {
            w.perform(a);
        }
        assert_eq!(turn, w.turn());
        assert_eq!(before, w.player().dread);
        assert!(w.carried_items().contains(&id));
        w.magic.arcane.orb_until = w.turn() + 500;
        w.refresh_sight();
        dice(&mut w, (2, 2));
        let cast = Action::Spell(Spell::FireHands, Aim::new(here.offset(1, 0)), Some(id));
        let events = w.perform(cast);
        assert!(events.iter().any(|e|matches!(e,Event::Cast(c) if c.spell==Some(Spell::FireHands)&&c.outcome==CastOutcome::Failed)));
        assert!(!w.carried_items().contains(&id));
        assert!(!w.knows_spell(Spell::FireHands));
        w.perform(cast);
        assert_eq!(turn + 1, w.turn());
        let sheet = give(&mut w, ItemKind::SpellScroll);
        w.items[sheet.0 as usize].fuel = Spell::FireHands as u32;
        dice(&mut w, (6, 6));
        w.perform(Action::StudySpell(sheet, Spell::FireHands));
        assert!(w.knows_spell(Spell::FireHands) && !w.carried_items().contains(&sheet));
    }
    #[test]
    fn spells_replay_with_school_rolls_prices_and_expiry() {
        let mut w = world(Background::Mage);
        dice(&mut w, (5, 5));
        let mut replay = Replay::new(&w);
        let cast = Action::Spell(Spell::WizardLightOrb, Aim::new(w.player().pos), None);
        replay.actions.push(cast);
        let events = w.perform(cast);
        assert!(events.iter().any(|e|matches!(e,Event::Check(c) if c.school==Some(School::Arcane) && c.attribute==Attribute::Wisdom && c.describe().contains("Arcane magic"))));
        assert_eq!(w.arcane().orb_until, replay.start.turn() + 320);
        assert_eq!(w.player().dread, 1);
        assert_eq!(w, replay.run());
        let bytes = postcard::to_allocvec(&w).unwrap();
        assert_eq!(w, postcard::from_bytes::<World>(&bytes).unwrap());
        w.perform(Action::DismissArcane(Spell::WizardLightOrb));
        assert_eq!(w.arcane().orb_until, 0);
    }
    #[test]
    fn school_training_costs_points_and_unlocks_only_that_schools_advanced_book() {
        let mut w = world(Background::Thief);
        let train = Action::TrainSchool(School::Blood);
        w.camp.points = 6;
        w.perform(train);
        assert_eq!(w.school_rating(School::Blood), 1);
        w.build_camp(w.player().pos);
        w.start_at_camp(0);
        w.camp.points = 6;
        for _ in 0..3 {
            w.perform(train);
        }
        assert_eq!(w.camp.points, 0);
        assert_eq!(w.school_rating(School::Blood), 3);
        assert_eq!(w.school_rating(School::Arcane), 1);
        let id = give(&mut w, School::Blood.book());
        assert!(w.study_refusal(id, Spell::CrimsonEruption).is_none());
        assert!(w.study_refusal(id, Spell::RedSight).is_some());
        assert!(w.required_rank(Spell::ChainLightning).is_some());
    }
}
