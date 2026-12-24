//! Twelve prepared rites. Saved manuals and story grants keep their original IDs.
//! Materials are committed once, the price and the roll only on the last turn.
use crate::{
    action::{cost, Action},
    actor::ActorId,
    check::{self, Difficulty, Modifier},
    combat::Family,
    geom::GridPos,
    liquids::Liquid,
    noise::Sound,
    rite::{CastOutcome, Miscast, Price, RiteChoice, RiteId, RiteRow, Target},
    ritual_kit::{KitAction, RitualKit},
    rules::{Attribute, Skill},
    spells::School,
    task::{Job, Task},
    world::{Event, World},
    wound::{Location, Severity},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ritual {
    EternalFlame,
    WardTheThreshold,
    SeverTheThread,
    Unseal,
    BloodPreservation,
    BloodScrying,
    BloodPact,
    TheBloodRite,
    NameTheDead,
    BindAWhisperer,
    BindTheRisen,
    TheLongSleep,
}
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum RitualAction {
    Prepare(Ritual, Option<Attribute>, bool),
    Kit(KitAction),
    Kindle,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Success,
    Critical,
    Fumble,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Grade {
    Minor,
    Greater,
    Grand,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Traveller {
    pub(crate) kit: RitualKit,
    scry_until: u64,
    pub(crate) pact: bool,
    // These pages share an old ID with a spell. A lesson taken after
    // version 62 only grants the rite. Older readers keep both.
    ritual_only: Vec<RiteId>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rituals {
    pub(crate) bag: Traveller,
    pub(crate) arcane: crate::arcane_rites::ArcaneRites,
    binding: Option<(GridPos, u64, bool)>,
}
impl Traveller {
    /// For the test scripts: scrying until a turn.
    pub(crate) fn qa_scry(&mut self, until: u64) {
        self.scry_until = until;
    }
}
impl Rituals {
    pub(crate) fn reset_looter(&mut self) {
        self.bag = Traveller::default();
        self.binding = None;
    }
}

#[derive(Deserialize)]
struct Rules {
    list: Vec<Definition>,
    bonus: [i32; 7],
    blood_yield: (u32, u32),
    scry_turns: (u64, u64),
    scry_radius: u32,
    circle_turns: u64,
    backlash_dread: i32,
    wake_radius: i32,
}
#[derive(Deserialize)]
struct Definition {
    rite: Ritual,
    school: School,
    grade: Grade,
    turns: u32,
    difficulty: Difficulty,
    radius: i32,
    prices: Vec<Price>,
}
#[derive(Deserialize)]
struct Words {
    rites: HashMap<Ritual, (String, String)>,
    grades: [String; 3],
    lines: HashMap<String, String>,
}
static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let d: Rules = ron::from_str(include_str!("../../../data/rituals.ron")).expect("ritual rules");
    assert_eq!(d.list.len(), Ritual::ALL.len());
    for (r, def) in Ritual::ALL.iter().zip(&d.list) {
        assert_eq!(*r, def.rite);
    }
    d
});
static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/rituals.ron")).expect("ritual prose")
});
pub fn line(k: &str) -> &'static str {
    &WORDS.lines[k]
}
fn say(e: &mut Vec<Event>, k: &str) {
    e.push(Event::Message(line(k).into()));
}
fn named(k: &str, r: Ritual) -> String {
    line(k).replace("{rite}", r.name())
}
impl Ritual {
    pub const ALL: [Ritual; 12] = [
        Self::EternalFlame,
        Self::WardTheThreshold,
        Self::SeverTheThread,
        Self::Unseal,
        Self::BloodPreservation,
        Self::BloodScrying,
        Self::BloodPact,
        Self::TheBloodRite,
        Self::NameTheDead,
        Self::BindAWhisperer,
        Self::BindTheRisen,
        Self::TheLongSleep,
    ];
    // When two manuscripts teach the same working, either satisfies its requirement.
    pub fn from_legacy(r: RiteId) -> Self {
        use RiteId::*;
        match r {
            CorpseLight => Self::EternalFlame,
            WardTheThreshold => Self::WardTheThreshold,
            SeverTheThread | BlackFire => Self::SeverTheThread,
            Unseal => Self::Unseal,
            BloodMend => Self::BloodPreservation,
            RedSight => Self::BloodScrying,
            BorrowedStrength => Self::BloodPact,
            BloodRite => Self::TheBloodRite,
            NameTheDead | SpeakWithTheDead | GraveSight => Self::NameTheDead,
            BindAWhisperer | Shroud => Self::BindAWhisperer,
            BindTheRisen => Self::BindTheRisen,
            TheLongSleep | StillTheRestless | CallTheBones => Self::TheLongSleep,
        }
    }
    pub fn legacy(self) -> RiteId {
        match self {
            Self::EternalFlame => RiteId::CorpseLight,
            Self::WardTheThreshold => RiteId::WardTheThreshold,
            Self::SeverTheThread => RiteId::SeverTheThread,
            Self::Unseal => RiteId::Unseal,
            Self::BloodPreservation => RiteId::BloodMend,
            Self::BloodScrying => RiteId::RedSight,
            Self::BloodPact => RiteId::BorrowedStrength,
            Self::TheBloodRite => RiteId::BloodRite,
            Self::NameTheDead => RiteId::NameTheDead,
            Self::BindAWhisperer => RiteId::BindAWhisperer,
            Self::BindTheRisen => RiteId::BindTheRisen,
            Self::TheLongSleep => RiteId::TheLongSleep,
        }
    }
    fn def(self) -> &'static Definition {
        &RULES.list[self as usize]
    }
    pub fn name(self) -> &'static str {
        &WORDS.rites[&self].0
    }
    pub fn about(self) -> &'static str {
        &WORDS.rites[&self].1
    }
    pub fn turns(self) -> u32 {
        self.def().turns
    }
    pub fn grade(self) -> Grade {
        self.def().grade
    }
    pub fn radius(self) -> i32 {
        self.def().radius
    }
    pub fn difficulty(self) -> Difficulty {
        self.def().difficulty
    }
    pub fn school(self) -> School {
        self.def().school
    }
    pub fn prices(self) -> &'static [Price] {
        &self.def().prices
    }
    pub fn sacrifice(self) -> bool {
        self.def().prices.contains(&Price::Years)
    }
    fn cells(self, p: GridPos) -> impl Iterator<Item = GridPos> {
        let r = self.radius();
        (-r..=r).flat_map(move |y| (-r..=r).map(move |x| p.offset(x, y)))
    }
}

impl World {
    pub(crate) fn learn_ritual(&mut self, id: RiteId) {
        if self.knows(id) {
            return;
        }
        self.teach(id);
        if matches!(
            id,
            RiteId::BlackFire
                | RiteId::RedSight
                | RiteId::SpeakWithTheDead
                | RiteId::BloodMend
                | RiteId::BorrowedStrength
        ) {
            self.rituals.bag.ritual_only.push(id);
        }
    }
    pub(crate) fn legacy_spell_lesson(&self, id: RiteId) -> bool {
        self.knows(id) && !self.rituals.bag.ritual_only.contains(&id)
    }
    pub fn knows_ritual(&self, r: Ritual) -> bool {
        self.sorcery
            .known
            .iter()
            .any(|&id| Ritual::from_legacy(id) == r)
            // A successor cannot turn in the same errand a second time.
            || crate::story::rules().errands.iter().take(self.story.errands as usize)
                .any(|row| row.teaches.is_some_and(|id| Ritual::from_legacy(id) == r))
    }
    pub fn known_ritual_count(&self) -> usize {
        Ritual::ALL
            .into_iter()
            .filter(|&r| self.knows_ritual(r))
            .count()
    }
    pub fn scry_until(&self) -> u64 {
        self.rituals.bag.scry_until
    }
    pub fn blood_pact(&self) -> bool {
        self.rituals.bag.pact
    }
    pub fn scrying_reach(&self) -> u32 {
        if self.turn() < self.rituals.bag.scry_until {
            RULES.scry_radius
        } else {
            0
        }
    }
    pub fn binding_circle(&self) -> Option<GridPos> {
        self.rituals
            .binding
            .filter(|(_, until, _)| *until > self.turn())
            .map(|x| x.0)
    }
    pub fn has_eternal_flame(&self) -> bool {
        self.carried_items()
            .iter()
            .any(|&id| self.item(id).eternal())
    }
    fn ritual_difficulty(&self, r: Ritual) -> Difficulty {
        if r == Ritual::SeverTheThread && !self.lore().cursed.is_empty() {
            Difficulty::Severe
        } else {
            r.difficulty()
        }
    }
    fn circle_clear(&self, r: Ritual) -> bool {
        let here = self.player().pos;
        r.radius() == 0
            || r.cells(here).all(|p| {
                let tile = self.levels[p.level].tile(p.x, p.y);
                (tile.is_walkable()
                    || (r == Ritual::Unseal && matches!(tile, crate::tile::Tile::Mound(_))))
                    && self.liquid_at(p) != Some(Liquid::Water)
                    && self.actor_at(p).is_none_or(|a| {
                        a == ActorId::PLAYER
                            || r == Ritual::SeverTheThread
                                && (self.actor(a).kind == crate::actor::ActorKind::BloodBound
                                    || self.sorcery.bound_dead.is_some_and(|(b, _)| b == a))
                    })
            })
    }
    fn ritual_site(&self, r: Ritual) -> Result<Target, String> {
        use Ritual::*;
        if self.at_camp() && !matches!(r, EternalFlame | BloodPreservation) {
            return Err(line("camp").into());
        }
        match r {
            EternalFlame | WardTheThreshold | SeverTheThread | Unseal => {
                self.arcane_site(r).map(|_| Target::Nothing)
            }
            BloodPact if self.blood_pact() => Err(line("active").into()),
            BloodScrying if self.scrying_reach() > 0 => Err(line("active").into()),
            TheLongSleep
                if !self.is_open_sky(self.player().pos.level)
                    && self.long_sleepers().is_empty() =>
            {
                Err(line("no_sleepers").into())
            }
            BindTheRisen if self.binding_circle().is_some() => Err(line("binding_busy").into()),
            BloodPreservation | BloodPact | BloodScrying | BindTheRisen => Ok(Target::Nothing),
            _ => self.rite_target(r.legacy()),
        }
    }
    fn ritual_payment_error(&self, r: Ritual, a: Option<Attribute>) -> Option<String> {
        if r.sacrifice() != a.is_some() {
            return Some(line("invalid").into());
        }
        if a.is_some_and(|attr| self.player().character.attribute(attr) <= 1) {
            return Some(line("attribute").into());
        }
        for &price in &r.def().prices {
            if let Price::Offering(per) = price {
                let s = per * self.tier_here() as u32;
                if self.offering_goods(s * 10).is_none() {
                    return Some(line("missing").replace("{silver}", &s.to_string()));
                }
            }
        }
        None
    }
    fn cannot_prepare(&self, r: Ritual, a: Option<Attribute>) -> Option<String> {
        if !self.knows_ritual(r) {
            return Some(line("unknown").into());
        }
        let h = &self.player().health;
        if h.is_down() || h.is_bleeding() {
            return Some(line("unwell").into());
        }
        if let Err(why) = self.ritual_site(r) {
            return Some(why);
        }
        if !self.circle_clear(r) {
            return Some(line("room").replace("{size}", &(r.radius() * 2 + 1).to_string()));
        }
        self.ritual_payment_error(r, a)
            .or_else(|| self.missing_materials(r))
    }
    pub fn ritual_details(&self, r: Ritual, a: Option<Attribute>) -> Vec<String> {
        let d = self.ritual_difficulty(r);
        let terms = line("terms")
            .replace("{grade}", &WORDS.grades[r.grade() as usize])
            .replace("{school}", r.school().name())
            .replace("{turns}", &r.turns().to_string())
            .replace("{difficulty}", d.name())
            .replace("{target}", &d.target().to_string());
        let price = r
            .def()
            .prices
            .iter()
            .map(|&p| match (p, a) {
                (Price::Years, Some(attr)) => line("sacrifice").replace("{attribute}", attr.name()),
                (Price::Offering(per), _) => {
                    let value = per * self.tier_here() as u32;
                    if let Some(goods) = self.offering_goods(value * 10) {
                        let names = goods
                            .iter()
                            .map(|&i| self.item(i).display_name())
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!(
                            "{} · {}",
                            p.words(self.tier_here()),
                            line("offer").replace("{goods}", &names)
                        )
                    } else {
                        p.words(self.tier_here())
                    }
                }
                _ => p.words(self.tier_here()),
            })
            .collect::<Vec<_>>()
            .join(" + ");
        let mut lines = vec![
            format!("{terms} · {}", r.about()),
            self.ritual_recipe(r),
            line("price").replace("{price}", &price),
        ];
        if let Some(reason) = self.cannot_prepare(r, a) {
            lines.push(reason);
        }
        lines
    }
    pub fn ritual_kit_rows(&self) -> Vec<RiteRow> {
        self.kit_rows()
    }
    pub(crate) fn prepared_rows(&self) -> Vec<RiteRow> {
        let mut rows = Vec::new();
        for r in Ritual::ALL.into_iter().filter(|&r| self.knows_ritual(r)) {
            let attrs = if r.sacrifice() {
                Attribute::ALL.map(Some).to_vec()
            } else {
                vec![None]
            };
            for a in attrs {
                let details = self.ritual_details(r, a);
                let label = a.map_or_else(
                    || r.name().to_owned(),
                    |attr| named("give", r).replace("{attribute}", attr.name()),
                );
                rows.push(RiteRow {
                    label,
                    price: line("time").replace("{turns}", &r.turns().to_string()),
                    live: details.len() == 3,
                    note: details.last().unwrap().clone(),
                    act: Action::Ritual(RitualAction::Prepare(r, a, false)),
                });
            }
        }
        if self.can_kindle() {
            rows.push(RiteRow {
                label: line("kindle").into(),
                price: line("time").replace("{turns}", "1"),
                live: true,
                note: line("kindle_note").into(),
                act: Action::Ritual(RitualAction::Kindle),
            });
        }
        for (item, id) in self.carried_scrolls() {
            let r = Ritual::from_legacy(id);
            let block = self.study_bar(item, id);
            rows.push(RiteRow {
                label: named("read", r),
                price: line("time")
                    .replace("{turns}", &crate::rite::rites().study_turns.to_string()),
                live: block.is_none(),
                note: block.unwrap_or_else(|| r.about().into()),
                act: Action::Study(item),
            });
        }
        if self.sorcery.bound && self.haunt.is_some() {
            rows.extend(
                self.rite_rows()
                    .into_iter()
                    .filter(|r| r.act == Action::AskScout),
            );
        }
        rows
    }

    pub(crate) fn perform_ritual(&mut self, cmd: RitualAction, e: &mut Vec<Event>) -> u32 {
        let (r, a, confirmed) = match cmd {
            RitualAction::Kit(act) => return self.kit_act(act, e),
            RitualAction::Kindle => return self.kindle(e),
            RitualAction::Prepare(r, a, confirmed) => (r, a, confirmed),
        };
        if let Some(reason) = self.cannot_prepare(r, a) {
            e.push(Event::Message(reason));
            return 0;
        }
        if r.sacrifice() && !confirmed {
            say(e, "confirm");
            return 0;
        }
        if !self.consume_materials(r, e) {
            return 0;
        }
        e.push(Event::Message(named("prepare", r)));
        self.task = Some(Task {
            job: Job::Ritual {
                rite: r,
                attribute: a,
                done: 1,
            },
            target: None,
            tool: None,
            loudness: 0,
            sound: Sound::RiteCast,
            stamina: 0,
        });
        cost::WAIT
    }

    pub(crate) fn prepare_turn(
        &mut self,
        rite: Ritual,
        attribute: Option<Attribute>,
        done: u32,
        e: &mut Vec<Event>,
    ) -> u32 {
        if !self.circle_clear(rite) {
            self.task = None;
            say(e, "broken");
            return 0;
        }
        let done = done + 1;
        if done < rite.turns() {
            self.task.as_mut().unwrap().job = Job::Ritual {
                rite,
                attribute,
                done,
            };
            return cost::WAIT;
        }
        self.task = None;
        let target = match self.ritual_site(rite) {
            Ok(t) => t,
            Err(why) => {
                e.push(Event::Message(why));
                say(e, "stop");
                return 0;
            }
        };
        if let Some(why) = self.ritual_payment_error(rite, attribute) {
            e.push(Event::Message(why));
            say(e, "stop");
            return 0;
        }
        self.complete_ritual(rite, attribute, target, e);
        cost::WAIT
    }
    fn complete_ritual(
        &mut self,
        r: Ritual,
        a: Option<Attribute>,
        target: Target,
        e: &mut Vec<Event>,
    ) {
        let s = r.school();
        let rating = self.school_rating(s);
        let bonus = RULES.bonus[usize::from(rating).min(RULES.bonus.len() - 1)];
        let mut mods = vec![Modifier::new(s.name(), bonus)];
        let mut ch = self.player().character.clone();
        let attr = s.attribute();
        if attr == Attribute::Willpower && ch.fear() == 1 {
            mods.push(Modifier::new(crate::spells::line("shaken"), -1));
        }
        ch.force_attribute(Attribute::Wisdom, ch.attribute(attr));
        let diff = self.ritual_difficulty(r);
        let mut roll = check::check(&mut self.play_rng, &ch, Skill::Witchcraft, diff, mods);
        roll.attribute = attr;
        let (success, critical, fumble) = (roll.success, roll.critical, roll.fumble);
        let mut cast = self.cast_snapshot(r.legacy(), target);
        cast.ritual = Some(r);
        cast.area = r.cells(self.player().pos).collect();
        let choice = a.map_or(RiteChoice::None, RiteChoice::Give);
        crate::noise::cue(e, Sound::RiteCast, self.player().pos);
        e.push(Event::Check(roll));
        if !success
            && !fumble
            && diff == Difficulty::Standard
            && self.perk(crate::perk::Perk::SteadyRite)
        {
            say(e, "steady");
        } else {
            for &p in &r.def().prices {
                self.pay_price(p, critical, choice, e, &mut cast.prices);
            }
        }
        if self.over.is_some() {
            e.push(Event::Cast(Box::new(cast)));
            return;
        }
        if !success {
            crate::noise::cue(e, Sound::RiteFail, self.player().pos);
        }
        if critical {
            say(e, "critical");
        }
        cast.outcome = if fumble {
            CastOutcome::Miscast(Miscast::Reversed)
        } else if critical {
            CastOutcome::Critical
        } else if success {
            CastOutcome::Success
        } else {
            CastOutcome::Failed
        };
        if success || fumble {
            let outcome = if fumble {
                Outcome::Fumble
            } else if critical {
                Outcome::Critical
            } else {
                Outcome::Success
            };
            self.ritual_effect(r, target, outcome, e);
        } else {
            say(e, "failure");
        }
        e.push(Event::Cast(Box::new(cast)));
    }
    fn ritual_effect(&mut self, r: Ritual, target: Target, outcome: Outcome, e: &mut Vec<Event>) {
        use Ritual::*;
        if r.school() == School::Arcane {
            self.arcane_complete(r, outcome, e);
            return;
        }
        if outcome == Outcome::Fumble {
            self.player_mut().dread += RULES.backlash_dread;
            if r.school() == School::Blood {
                say(e, "blood_fumble");
                self.add_wound(Location::Body, Severity::Light, e);
            } else {
                say(e, "necro_fumble");
                self.call_the_dead(self.player().pos, RULES.wake_radius, e);
            }
            return;
        }
        let critical = outcome == Outcome::Critical;
        match r {
            BloodPreservation => {
                let n = if critical {
                    RULES.blood_yield.1
                } else {
                    RULES.blood_yield.0
                };
                self.preserve_blood(n);
                e.push(Event::Message(
                    line("vessel").replace("{n}", &n.to_string()),
                ));
            }
            BloodScrying => {
                self.rituals.bag.scry_until = self.turn()
                    + if critical {
                        RULES.scry_turns.1
                    } else {
                        RULES.scry_turns.0
                    };
                say(e, "sight");
            }
            BloodPact => {
                self.rituals.bag.pact = true;
                say(e, "pact");
            }
            BindTheRisen => {
                self.rituals.binding = Some((
                    self.player().pos,
                    self.turn() + RULES.circle_turns,
                    critical,
                ));
                say(e, "binding");
            }
            TheBloodRite | NameTheDead | BindAWhisperer | TheLongSleep => {
                self.rite_works(r.legacy(), target, RiteChoice::None, 1, e);
            }
            _ => unreachable!(),
        }
    }
    pub(crate) fn fulfil_pact(&mut self, e: &mut Vec<Event>) -> bool {
        if !std::mem::take(&mut self.rituals.bag.pact) {
            return false;
        }
        let h = &mut self.player_mut().health;
        h.dying = None;
        h.stabilised = true;
        h.bleed_clock = 0;
        self.dress_body_wounds(self.time);
        say(e, "saved");
        true
    }
    pub(crate) fn end_pact_in_camp(&mut self, e: &mut Vec<Event>) {
        if self.blood_pact() && self.at_camp() {
            self.rituals.bag.pact = false;
            say(e, "broken_pact");
        }
    }
    pub(crate) fn rituals_turn(&mut self, e: &mut Vec<Event>) {
        self.arcane_rites_turn(e);
        if self.rituals.bag.scry_until != 0 && self.rituals.bag.scry_until <= self.turn() {
            self.rituals.bag.scry_until = 0;
            say(e, "faded");
        }
        let Some((p, until, critical)) = self.rituals.binding else {
            return;
        };
        if self.turn() >= until
            || Ritual::BindTheRisen
                .cells(p)
                .any(|at| self.liquid_at(at) == Some(Liquid::Water))
        {
            self.rituals.binding = None;
            say(e, "expired");
            return;
        }
        let max = self.player().character.skill(Skill::Witchcraft) as u32;
        let subject = Ritual::BindTheRisen
            .cells(p)
            .filter_map(|at| self.actor_at(at))
            .find(|&id| {
                id != ActorId::PLAYER
                    && self.actor(id).alive
                    && self
                        .actor(id)
                        .kind
                        .stats()
                        .is_some_and(|s| s.family == Family::Risen && s.tier <= max)
                    && self.actor(id).kind != crate::actor::ActorKind::HalfHand
                    && self.lord_of(id).is_none()
                    && self.hand_of_actor(id).is_none()
                    && self.hand_of(id).is_none()
                    && self.sorcery.bound_dead.is_none_or(|(b, _)| id != b)
                    && !self.necro_servant(id)
                    && self.later.called.is_none_or(|(b, _)| id != b)
            });
        if let Some(id) = subject {
            self.rituals.binding = None;
            self.rite_works(
                RiteId::BindTheRisen,
                Target::Dead(id),
                RiteChoice::None,
                if critical { 2 } else { 1 },
                e,
            );
        }
    }
    /// The scripted run then uses only normal actions and the ordinary menu.
    pub fn qa_ritual_start(&mut self) {
        use crate::{background::Background, entity::StructureKind};
        *self = Self::from_rows(
            &[
                "#############",
                "#...........#",
                "#...........#",
                "#...........#",
                "#.....@C....#",
                "#...........#",
                "#...........#",
                "#...........#",
                "#############",
            ],
            Background::Mage,
            7,
        );
        for s in &mut self.structures {
            if s.kind == StructureKind::Chest {
                s.locked = true;
            }
        }
        for r in Ritual::ALL {
            self.teach(r.legacy());
        }
        self.sorcery.light_until = 10_000;
        self.player_mut()
            .character
            .set_skill(Skill::Witchcraft, 6, i32::MAX);
        self.qa_supply_kit();
        self.refresh_sight();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        actor::ActorKind,
        entity::{ItemKind, StructureKind},
        save::Replay,
    };
    fn chamber() -> World {
        let mut w = World::empty(7);
        w.qa_ritual_start();
        w
    }
    fn start(r: Ritual) -> Action {
        Action::Ritual(RitualAction::Prepare(r, None, false))
    }
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("dice not found")
    }
    fn finish(w: &mut World, r: Ritual, want: (i32, i32)) -> Vec<Event> {
        let mut events = w.perform(start(r));
        for turn in 1..r.turns() {
            assert!(
                w.task.is_some(),
                "{} stopped at turn {turn}: {events:?}",
                r.name()
            );
            if turn + 1 == r.turns() {
                dice(w, want);
            }
            events = w.perform(Action::Continue);
        }
        assert!(w.task.is_none());
        events
    }

    #[test]
    fn twelve_rites_are_distinct_and_legacy_pages_never_give_two_rows() {
        let mut w = chamber();
        for id in RiteId::every() {
            w.teach(id);
        }
        assert_eq!(w.known_ritual_count(), 12);
        let rows = w.magic_rows();
        assert!(!rows.iter().any(|row| matches!(row.act, Action::Rite(..))));
        for r in Ritual::ALL {
            assert_eq!(Ritual::from_legacy(r.legacy()), r);
            let chosen=rows.iter().filter(|row|matches!(row.act,Action::Ritual(RitualAction::Prepare(id,_,false)) if id==r)).count();
            assert_eq!(
                chosen,
                if r.sacrifice() {
                    Attribute::ALL.len()
                } else {
                    1
                }
            );
            assert!(!r.about().is_empty() && !r.def().prices.is_empty());
            assert!(!w.ritual_recipe(r).is_empty());
        }
        for school in School::ALL {
            let grades: Vec<_> = Ritual::ALL
                .iter()
                .filter(|r| r.school() == school)
                .map(|r| r.grade())
                .collect();
            assert_eq!(
                grades,
                vec![Grade::Minor, Grade::Greater, Grade::Greater, Grade::Grand]
            );
        }
    }
    #[test]
    fn preparation_can_be_stopped_restarted_saved_and_replayed() {
        let mut w = chamber();
        let r = Ritual::EternalFlame;
        let mut replay = Replay::new(&w);
        let original = w.rituals.bag.kit.clone();
        let mut actions = vec![start(r), Action::Continue, Action::Stop, start(r)];
        actions.extend(std::iter::repeat_n(
            Action::Continue,
            r.turns() as usize - 1,
        ));
        for (i, &action) in actions.iter().enumerate() {
            let events = w.perform(action);
            if i == 0 {
                assert!(w.task.is_some(), "{events:?}");
                assert_ne!(w.rituals.bag.kit, original);
            }
            if i == 2 {
                assert!(w.task.is_none() && !w.has_eternal_flame());
                assert_eq!(w.player().dread, 0);
            }
            if i == 10 {
                let bytes = postcard::to_allocvec(&w).unwrap();
                w = postcard::from_bytes(&bytes).unwrap();
                assert_eq!(w.task_progress().unwrap().done, 8);
            }
        }
        assert_eq!(w.turn(), 32);
        assert!(w.has_eternal_flame());
        replay.actions = actions;
        assert_eq!(replay.run(), w);
    }
    #[test]
    fn an_empty_room_never_costs_an_attribute() {
        let mut w = chamber();
        let k = w.rituals.bag.kit.clone();
        let r = Ritual::TheLongSleep;
        let a = Attribute::Wisdom;
        let stat = w.player().character.attribute(a);
        let prepare = || Action::Ritual(RitualAction::Prepare(r, Some(a), true));
        w.perform(prepare());
        assert_eq!(w.turn(), 0);
        assert!(w.task.is_none());
        assert_eq!(w.rituals.bag.kit, k);
        let id = w
            .spawn_actor(ActorKind::BoneWalker, w.player().pos.offset(4, 0))
            .unwrap();
        w.actors[id.0 as usize].mind.state = crate::ai::State::Idle;
        assert!(w.long_sleepers().contains(&id));
        w.actors[id.0 as usize].next_time = 100_000;
        let events = w.perform(prepare());
        assert!(w.task.is_some(), "{events:?}");
        w.actors[id.0 as usize].mind.state = crate::ai::State::Dormant;
        for _ in 1..r.turns() {
            w.perform(Action::Continue);
        }
        assert!(w.task.is_none());
        assert_eq!(w.player().character.attribute(a), stat);
        assert_eq!(w.sorcerer_marks(), 0);
    }

    #[test]
    fn old_spell_grants_survive_but_new_lessons_only_teach_the_rite() {
        use crate::spells::Spell;
        let mut w = chamber();
        w.sorcery.known.clear();
        w.teach(RiteId::BlackFire);
        assert!(w.knows_spell(Spell::BlackFire));
        w.sorcery.known.clear();
        w.learn_ritual(RiteId::BlackFire);
        assert!(w.knows_ritual(Ritual::SeverTheThread));
        assert!(!w.knows_spell(Spell::BlackFire));
        assert!(!w.knows_ritual(Ritual::BloodScrying));
        assert!(!w.knows_ritual(Ritual::BindTheRisen));
        w.story.errands = 4;
        assert!(w.knows_ritual(Ritual::BloodScrying));
        assert!(w.knows_ritual(Ritual::BindTheRisen));
        assert!(!w.knows_spell(Spell::RedSight));
    }

    #[test]
    fn sacrifice_requires_a_real_choice_and_confirmation_before_spending() {
        let mut w = chamber();
        let attr = Attribute::Wisdom;
        let r = Ritual::Unseal;
        let before = w.player().character.attribute(attr);
        assert!(before > 1);
        let kit = w.rituals.bag.kit.clone();
        for a in [
            start(r),
            Action::Ritual(RitualAction::Prepare(r, Some(attr), false)),
        ] {
            w.perform(a);
            assert!(w.task.is_none());
            assert_eq!(w.turn(), 0);
            assert_eq!(w.rituals.bag.kit, kit);
        }
        let e = w.perform(Action::Ritual(RitualAction::Prepare(r, Some(attr), true)));
        assert!(w.task.is_some(), "{e:?}");
        for _ in 1..r.turns() - 1 {
            w.perform(Action::Continue);
        }
        assert_eq!(w.player().character.attribute(attr), before);
        dice(&mut w, (6, 6));
        w.perform(Action::Continue);
        assert_eq!(w.player().character.attribute(attr), before - 1);
        assert_eq!(w.sorcery.years, 1);
        assert_eq!(w.turn(), 300);
        assert!(w
            .structures()
            .any(|(_, s)| s.kind == StructureKind::Chest && !s.locked));
    }
    #[test]
    fn real_blood_is_preserved_once_and_the_pact_catches_one_fall() {
        let mut w = chamber();
        let count = |w: &World| {
            w.carried_items()
                .iter()
                .filter(|&&id| w.item(id).kind == ItemKind::Amphora)
                .count()
        };
        let vessels = count(&w);
        assert!(vessels > 0);
        let e = finish(&mut w, Ritual::BloodPreservation, (5, 5));
        assert_eq!(w.preserved_blood(), 2, "{e:?}");
        assert_eq!(count(&w), vessels);
        assert!(w.missing_materials(Ritual::BloodPreservation).is_some());
        let marks = w.sorcerer_marks();
        let e = finish(&mut w, Ritual::BloodPact, (6, 6));
        assert!(w.blood_pact(), "{e:?}");
        assert_eq!(w.preserved_blood(), 0);
        assert_eq!(w.sorcerer_marks(), marks + 1);
        w.add_wound(Location::Body, Severity::Serious, &mut vec![]);
        w.fall_dying(&mut vec![]);
        assert!(!w.blood_pact() && !w.player().health.is_down() && w.player().health.stabilised);
        assert!(!w.player().health.is_bleeding());
        assert!(w.next_recovery(Severity::Serious).is_some());
        w.fall_dying(&mut vec![]);
        assert!(w.player().health.is_down());
    }
    #[test]
    fn scrying_uses_willpower_and_expires_without_extending_the_spell() {
        let mut w = chamber();
        let e = finish(&mut w, Ritual::BloodScrying, (5, 5));
        assert!(e.iter().any(|event| matches!(event,Event::Check(c) if c.attribute==Attribute::Willpower && c.skill==Skill::Witchcraft)));
        let id = w
            .spawn_actor(ActorKind::Shambler, w.player().pos.offset(3, 0))
            .unwrap();
        assert!(w.red_sighted(id));
        assert_eq!(w.red_reach(), 16);
        assert_eq!(w.sorcery.red_until, 0);
        w.time = w.scry_until() * crate::schedule::TURN;
        w.rituals_turn(&mut vec![]);
        assert!(!w.red_sighted(id));
    }
    #[test]
    fn a_circle_waits_until_a_risen_creature_enters_and_binds_only_one() {
        let mut w = chamber();
        let p = w.player().pos;
        let e = finish(&mut w, Ritual::BindTheRisen, (5, 5));
        assert_eq!(w.binding_circle(), Some(p), "{e:?}");
        let a = w
            .spawn_actor(ActorKind::BoneWalker, p.offset(0, 1))
            .unwrap();
        w.rituals_turn(&mut vec![]);
        assert!(w.binding_circle().is_none());
        assert_eq!(w.sorcery.bound_dead, Some((a, w.turn() + 8640)));
        w.spawn_actor(ActorKind::Shambler, p.offset(-1, 0)).unwrap();
        w.rituals_turn(&mut vec![]);
        assert_eq!(w.sorcery.bound_dead.unwrap().0, a);
    }
    #[test]
    fn washing_a_circle_interrupts_preparation_before_the_mark_is_paid() {
        let mut w = chamber();
        let r = Ritual::BindTheRisen;
        let mark = w.sorcerer_marks();
        w.perform(start(r));
        assert!(w.task().is_some());
        w.splash(w.player().pos, Liquid::Water, &mut vec![]);
        w.perform(Action::Continue);
        assert!(w.task().is_none());
        assert_eq!(mark, w.sorcerer_marks());
        assert!(w.binding_circle().is_none());
        assert!(w.missing_materials(r).is_some());
    }
    #[test]
    fn an_unlearned_rite_and_the_wrong_field_take_nothing() {
        let mut w = chamber();
        let k = w.rituals.bag.kit.clone();
        w.perform(start(Ritual::TheBloodRite));
        assert!(w.task.is_none() && !w.story.blood_rite);
        w.sorcery.known.clear();
        w.perform(start(Ritual::BloodPreservation));
        assert_eq!(w.turn(), 0);
        assert!(w.task.is_none());
        assert_eq!(w.rituals.bag.kit, k);
    }

    #[test]
    fn a_kit_travels_but_a_waiting_circle_stays_in_its_own_field() {
        use crate::{
            background::Background,
            region::{move_field, MemoryShelf},
        };
        let b = Background::Mage;
        let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        if !w.at_camp() {
            w.travel(&mut vec![]);
        }
        w.learn_field(1);
        w.preserve_blood(2);
        let at = w.camp.trailhead.unwrap();
        w.rituals.binding = Some((at, w.turn() + RULES.circle_turns, false));
        let a = w
            .actors()
            .find(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.kind.stats().is_some_and(|s| s.family == Family::Risen)
            })
            .unwrap()
            .0;
        let pledge = (a, w.turn() + 10 * RULES.circle_turns);
        w.sorcery.bound_dead = Some(pledge);
        let mut shelf = MemoryShelf::default();
        for dest in [1, 0] {
            if !w.at_camp() {
                w.travel(&mut vec![]);
            }
            move_field(&mut w, dest, &mut shelf, &mut |_| {}).unwrap();
            assert_eq!(w.sorcery.bound_dead, (dest == 0).then_some(pledge));
            assert_eq!(w.preserved_blood(), 2);
            assert_eq!(w.binding_circle(), (dest == 0).then_some(at));
        }
    }

    #[test]
    fn the_pact_is_lost_on_coming_home() {
        let b = crate::background::Background::Mage;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.no_wandering = true;
        w.rituals.bag.pact = true;
        assert!(!w.at_camp());
        w.travel(&mut vec![]);
        assert!(w.at_camp());
        assert!(!w.blood_pact());
    }

    #[test]
    fn fumbles_pay_the_price_but_never_grant_the_reward() {
        let mut w = chamber();
        let prev = w.player().health.wounds.len();
        let e = finish(&mut w, Ritual::BloodPreservation, (1, 1));
        assert!(e
            .iter()
            .any(|ev| matches!(ev,Event::Cast(c) if matches!(c.outcome,CastOutcome::Miscast(_)))));
        assert_eq!(w.preserved_blood(), 0);
        assert!(w.player().health.wounds.len() > prev);
        assert!(w.player().dread > 0);
        assert!(w.missing_materials(Ritual::BloodPreservation).is_some());
    }
}
