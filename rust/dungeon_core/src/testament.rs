//! Sealed testaments, the stones that carry lore, and the journal.
//!
//! A sealed testament is a clay tablet left with the dead, and reading
//! one is a gamble the looter chooses to take. What is in it was settled
//! when it was sealed: a number from 1 to 20, low for a curse and high
//! for a gift. Lore read on the seal first says which way it leans, and
//! Lore in the reading moves the number a little.
//!
//! Lore itself comes in pieces. Those cut in stone are read where they
//! stand, on tablets and painted walls; those on clay, hide and bark
//! come out of testaments. Every piece read is kept in the journal, and
//! some carry a part of the Wyrm's true name.
//!
//! The numbers are in `data/testaments.ron` and the words in
//! `data/text/lore.ron`.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::ActorId;
use crate::ai::State;
use crate::brew::MakeRow;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemKind, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::rules::{Skill, MAX_RATING, MIN_RATING};
use crate::text::{text, Fragment};
use crate::world::{Event, World};

/// The numbers of `data/testaments.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestamentRules {
    pub judge_turns: u32,
    pub read_turns: u32,
    pub read_success: i32,
    pub read_critical: i32,
    pub read_fumble: i32,
    pub bands: (u8, u8, u8, u8, u8, u8, u8, u8),
    pub curse_dread: i32,
    pub lift_curse: u32,
    pub blind_turns: (u32, u32),
    pub weak_turns: (u32, u32),
    pub weak_pool: i32,
    pub panic_dread: i32,
    pub stir_most: usize,
    pub stir_reach: u32,
    pub stir_alarm: u32,
    pub map_reach: u32,
    pub blessing_eases: i32,
    pub stone_turns: u32,
    pub stone_percent: u32,
}

impl TestamentRules {
    pub fn parse(source: &str) -> Result<TestamentRules, String> {
        let data: TestamentRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/testaments.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let b = data.bands;
        let tops = [b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7];
        if tops.windows(2).any(|w| w[0] >= w[1]) || tops[0] < 1 || tops[7] >= 20 {
            return Err(
                "data/testaments.ron: the bands run upward from 1 and leave 20 for the lesson"
                    .into(),
            );
        }
        if data.blind_turns.0 > data.blind_turns.1 || data.weak_turns.0 > data.weak_turns.1 {
            return Err("data/testaments.ron: an affliction's shortest is its longest".into());
        }
        Ok(data)
    }
}

static RULES: OnceLock<TestamentRules> = OnceLock::new();

/// The testament numbers, read once: from the file beside the source in
/// a debug build, and from the copy built in otherwise.
pub fn rules() -> &'static TestamentRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/testaments.ron");
        let built_in = include_str!("../../../data/testaments.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => TestamentRules::parse(&source),
                Err(e) => Err(format!("data/testaments.ron: {e}")),
            }
        } else {
            TestamentRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// What a testament holds, worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fate {
    Curse,
    Affliction,
    Stir,
    Dust,
    Fragment,
    Map,
    Secret,
    Blessing,
    Lesson,
}

impl Fate {
    /// The band a roll of 1 to 20 falls in.
    pub fn of(roll: i32) -> Fate {
        let b = rules().bands;
        let tops = [b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7];
        const ALL: [Fate; 9] = [
            Fate::Curse,
            Fate::Affliction,
            Fate::Stir,
            Fate::Dust,
            Fate::Fragment,
            Fate::Map,
            Fate::Secret,
            Fate::Blessing,
            Fate::Lesson,
        ];
        let at = tops.iter().position(|top| roll <= *top as i32).unwrap_or(8);
        ALL[at]
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Curse => "curse",
            Self::Affliction => "affliction",
            Self::Stir => "stir",
            Self::Dust => "dust",
            Self::Fragment => "fragment",
            Self::Map => "map",
            Self::Secret => "secret",
            Self::Blessing => "blessing",
            Self::Lesson => "lesson",
        }
    }
}

/// What a seal looks like to one who can read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Omen {
    Good,
    Bad,
    /// It leans neither way.
    Plain,
    /// The reader could make nothing of it.
    Unread,
}

/// What the looter has read and what reading has done to them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lore {
    /// The pieces of the story read, by id, in the order they came.
    pub journal: Vec<String>,
    /// The parts of the Wyrm's true name known, as places in the name.
    pub name_parts: Vec<u8>,
    /// Seals looked over, and what they showed.
    pub judged: Vec<(ItemId, Omen)>,
    /// Stones read, whatever they held.
    pub stones: Vec<StructureId>,
    /// Skills a curse has taken a point from.
    pub cursed: Vec<Skill>,
    /// The turn sight comes back; 0 when it is not gone.
    pub blind_until: u64,
    /// The turn strength comes back, and the stamina it took with it.
    pub weak_until: u64,
    pub weak_pool: i32,
    /// A keeper's blessing, until the looter is back in camp.
    pub blessed: bool,
    /// The threads that have paid out, and at what count.
    pub paid: Vec<(crate::threads::Thread, u8)>,
}

fn say(events: &mut Vec<Event>, line: impl Into<String>) {
    events.push(Event::Message(line.into()));
}

/// "the first", "the second", for a part of the name.
pub(crate) fn ordinal(i: usize) -> &'static str {
    ["first", "second", "third", "fourth", "fifth", "sixth"][i.min(5)]
}

impl World {
    pub fn lore(&self) -> &Lore {
        &self.lore
    }

    /// The number a testament was sealed with, 1 to 20. It is the same
    /// each time it is asked, and nothing shows it.
    pub fn sealed_roll(&self, id: ItemId) -> i32 {
        // A mix of the item's number: the same tablet is the same gamble
        // however long it is carried.
        let mut x = (id.0 as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        (x % 20) as i32 + 1
    }

    /// Whether the looter's sight is gone for now.
    pub fn blinded(&self) -> bool {
        self.lore.blind_until > self.turn()
    }

    /// A check of the looter's on something written.
    pub(crate) fn lore_check(
        &mut self,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let tongue = self.old_tongue();
        if tongue != 0 {
            modifiers.push(Modifier::new("the old tongue", tongue));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Lore,
            difficulty,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        result
    }

    fn line_of<'a>(&mut self, lines: &'a [String]) -> &'a str {
        let i = self.play_rng.range(0, lines.len() as i32 - 1) as usize;
        &lines[i]
    }

    /// What the looter can do with the testaments they carry, as rows
    /// for the list of things to use.
    pub fn testament_rows(&self) -> Vec<MakeRow> {
        let d = rules();
        let mut rows = Vec::new();
        let sealed: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let item = self.item(*i);
                item.kind == ItemKind::Testament && !item.read
            })
            .collect();
        let have = format!("have {}", sealed.len());
        // The first whose seal has not been looked at, and the first to
        // break: one that reads well if there is one.
        if let Some(id) = sealed
            .iter()
            .find(|i| !self.lore.judged.iter().any(|(j, _)| j == *i))
        {
            rows.push(MakeRow {
                label: "Look over the seal of a testament".to_string(),
                price: have.clone(),
                note: format!(
                    "Lore at Hard, {} turns. Says whether it was left as a gift or a warning, and breaks nothing.",
                    d.judge_turns
                ),
                live: true,
                act: Action::Judge(*id),
            });
        }
        let omen = |i: &ItemId| {
            self.lore
                .judged
                .iter()
                .find(|(j, _)| j == i)
                .map(|(_, o)| *o)
        };
        for (want, label, note) in [
            (
                Some(Omen::Good),
                "Break open the testament with the good seal",
                "A gift, most likely.",
            ),
            (
                Some(Omen::Plain),
                "Break open the testament whose seal says nothing",
                "Neither a gift nor a warning, by its seal.",
            ),
            (
                Some(Omen::Unread),
                "Break open the testament whose seal you could not read",
                "It could be anything.",
            ),
            (
                None,
                "Break open a sealed testament",
                "It could be anything. A look at the seal first costs little.",
            ),
            (
                Some(Omen::Bad),
                "Break open the testament with the bad seal",
                "A warning, most likely. It will fetch its full price unread.",
            ),
        ] {
            if let Some(id) = sealed.iter().find(|i| omen(i) == want) {
                rows.push(MakeRow {
                    label: label.to_string(),
                    price: have.clone(),
                    note: format!(
                        "{note} Lore at Standard in the reading, {} turns. Read, it sells for half.",
                        d.read_turns
                    ),
                    live: true,
                    act: Action::ReadTestament(*id),
                });
            }
        }
        rows
    }

    /// Whether the looter has looked over the seal of a testament.
    pub(crate) fn seal_judged(&self, id: ItemId) -> bool {
        self.lore.judged.iter().any(|(j, _)| *j == id)
    }

    /// Reads the seal of a testament without breaking it.
    pub(crate) fn judge_testament(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let item = self.item(id);
        if !self.carried_items().contains(&id) || item.kind != ItemKind::Testament || item.read {
            say(events, "You have no sealed testament to hand.");
            return cost::FREE;
        }
        if self.lore.judged.iter().any(|(j, _)| *j == id) {
            say(events, "You have looked that seal over already.");
            return cost::FREE;
        }
        let result = self.lore_check(Difficulty::Hard, events);
        let fate = Fate::of(self.sealed_roll(id));
        let omen = if !result.success {
            Omen::Unread
        } else if fate <= Fate::Stir {
            Omen::Bad
        } else if fate >= Fate::Fragment {
            Omen::Good
        } else {
            Omen::Plain
        };
        self.lore.judged.push((id, omen));
        let t = &text().lore.testaments;
        let line = match omen {
            Omen::Good => self.line_of(&t.omen_good).to_string(),
            Omen::Bad => self.line_of(&t.omen_bad).to_string(),
            Omen::Plain => "The seal is a plain thumb of clay with a line scored across it. It promises nothing and threatens nothing.".to_string(),
            Omen::Unread => "You turn the seal to the light and make nothing of it. The marks are older than any you were taught.".to_string(),
        };
        say(events, line);
        d.judge_turns * cost::STEP
    }

    /// Breaks a testament open and takes what comes of it.
    pub(crate) fn read_testament_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let item = self.item(id);
        if !self.carried_items().contains(&id) || item.kind != ItemKind::Testament || item.read {
            say(events, "You have no sealed testament to hand.");
            return cost::FREE;
        }
        let result = self.lore_check(Difficulty::Standard, events);
        let shift = if result.fumble {
            d.read_fumble
        } else if result.critical {
            d.read_critical
        } else if result.success {
            d.read_success
        } else {
            0
        };
        let roll = (self.sealed_roll(id) + shift).clamp(1, 20);
        self.items[id.0 as usize].read = true;
        self.lore.judged.retain(|(j, _)| *j != id);
        say(
            events,
            "You crack the seal with your thumbnail and the clay comes apart along an old line.",
        );
        self.testament_result(Fate::of(roll), events);
        d.read_turns * cost::STEP
    }

    /// What one band of the table does.
    pub(crate) fn testament_result(&mut self, fate: Fate, events: &mut Vec<Event>) {
        let d = rules();
        let t = &text().lore.testaments;
        match fate {
            Fate::Curse => {
                let line = self.line_of(&t.curse).to_string();
                say(events, line);
                let able: Vec<Skill> = Skill::ALL
                    .into_iter()
                    .filter(|s| self.player().character.skill(*s) > MIN_RATING)
                    .collect();
                if able.is_empty() {
                    say(
                        events,
                        "There is nothing in you for it to take. It passes on.",
                    );
                } else {
                    let skill = able[self.play_rng.range(0, able.len() as i32 - 1) as usize];
                    let was = self.player().character.skill(skill);
                    self.player_mut()
                        .character
                        .set_skill(skill, was - 1, i32::MAX);
                    self.lore.cursed.push(skill);
                    say(
                        events,
                        format!(
                            "Cursed: your {} is {} until the curse is lifted in camp.",
                            skill.name(),
                            was - 1
                        ),
                    );
                }
                self.add_dread(d.curse_dread, events);
            }
            Fate::Affliction => {
                // The lines of the text run blindness, weakness, panic.
                let which = self.play_rng.range(0, 2) as usize;
                say(
                    events,
                    t.affliction[which.min(t.affliction.len() - 1)].clone(),
                );
                let now = self.turn();
                match which {
                    0 => {
                        let (lo, hi) = d.blind_turns;
                        let lasts = self.play_rng.range(lo as i32, hi as i32) as u64;
                        self.lore.blind_until = self.lore.blind_until.max(now + lasts);
                        say(
                            events,
                            "Blinded: you act as in darkness, light or no light, until it passes.",
                        );
                    }
                    1 => {
                        let (lo, hi) = d.weak_turns;
                        let lasts = self.play_rng.range(lo as i32, hi as i32) as u64;
                        if self.lore.weak_until <= now {
                            self.lore.weak_pool = d.weak_pool;
                            self.player_mut().health.pool_lost += d.weak_pool;
                            let most = self.player().stamina_max();
                            let p = self.player_mut();
                            p.stamina = p.stamina.min(most);
                        }
                        self.lore.weak_until = self.lore.weak_until.max(now + lasts);
                        say(
                            events,
                            format!(
                                "Weakened: your stamina pool is {} smaller until it passes.",
                                d.weak_pool
                            ),
                        );
                    }
                    _ => self.add_dread(d.panic_dread, events),
                }
            }
            Fate::Stir => {
                let line = self.line_of(&t.stir).to_string();
                say(events, line);
                self.stir_the_dead(events);
            }
            Fate::Dust => {
                let line = self.line_of(&t.dust).to_string();
                say(events, line);
            }
            Fate::Fragment => {
                if !self.find_fragment(false, events) {
                    let line = self.line_of(&t.dust).to_string();
                    say(events, line);
                }
            }
            Fate::Map => {
                let line = self.line_of(&t.map).to_string();
                say(events, line);
                self.keepers_plan(events);
                // The keepers drew their neighbours' ground in the margin.
                if let Some(name) = self.learn_next_field() {
                    say(
                        events,
                        format!("In the margin is a road and a second burial ground at the end of it: {name}. You could find it from the camp now."),
                    );
                }
            }
            Fate::Secret => {
                if !self.lord_secret(events) && !self.find_fragment(false, events) {
                    let line = self.line_of(&t.dust).to_string();
                    say(events, line);
                }
            }
            Fate::Blessing => {
                let line = self.line_of(&t.blessing).to_string();
                say(events, line);
                self.lore.blessed = true;
                say(
                    events,
                    "Blessed: dread comes on you more slowly until you are back in camp.",
                );
            }
            Fate::Lesson => {
                let line = self.line_of(&t.skill_point).to_string();
                say(events, line);
                let able: Vec<Skill> = Skill::ALL
                    .into_iter()
                    .filter(|s| self.player().character.skill(*s) < MAX_RATING)
                    .collect();
                if !able.is_empty() {
                    let skill = able[self.play_rng.range(0, able.len() as i32 - 1) as usize];
                    let was = self.player().character.skill(skill);
                    self.player_mut()
                        .character
                        .set_skill(skill, was + 1, i32::MAX);
                    say(
                        events,
                        format!("Your {} is {} now, and stays so.", skill.name(), was + 1),
                    );
                }
            }
        }
    }

    /// The tier of the place the looter is in, for what lore it holds.
    fn lore_tier(&self) -> u8 {
        self.district_at(self.player().pos).map_or(1, |d| d.tier)
    }

    /// Reads the next piece of the story the place allows: one cut in
    /// stone, or one that is carried. False when there is none left.
    pub(crate) fn find_fragment(&mut self, stone: bool, events: &mut Vec<Event>) -> bool {
        // The deeper the district, the later in the story its lore.
        let act = match self.lore_tier() {
            0..=2 => 1,
            3 | 4 => 2,
            _ => 3,
        };
        let open: Vec<&'static Fragment> = text()
            .lore
            .fragments
            .iter()
            .filter(|f| {
                f.medium.is_stone() == stone && f.act <= act && !self.lore.journal.contains(&f.id)
            })
            .collect();
        // The place's own thread first (builders in the shallow tombs,
        // the goddess in shrines and by priests, the Wyrm among kings);
        // within that, the earliest act: the story is told in order.
        let place = self.thread_of_place();
        let own: Vec<&'static Fragment> = open
            .iter()
            .copied()
            .filter(|f| place.is_some() && f.thread == place)
            .collect();
        let open = if own.is_empty() { open } else { own };
        let Some(first) = open.iter().map(|f| f.act).min() else {
            return false;
        };
        let of_act: Vec<&'static Fragment> = open.into_iter().filter(|f| f.act == first).collect();
        let f = of_act[self.play_rng.range(0, of_act.len() as i32 - 1) as usize];
        if !stone {
            let line = self.line_of(&text().lore.testaments.fragment).to_string();
            say(events, line);
        }
        self.add_fragment(f, events);
        say(events, "It is in your journal.");
        true
    }

    /// Several of the quiet dead near here get up.
    fn stir_the_dead(&mut self, events: &mut Vec<Event>) {
        let d = rules();
        let here = self.player().pos;
        let zone = self.zone_at(here);
        let mut sleepers: Vec<(u32, ActorId)> = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.mind.state == State::Dormant
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= d.stir_reach
                    && self.zone_at(a.pos) == zone
            })
            .map(|(id, a)| (a.pos.distance(here), id))
            .collect();
        sleepers.sort();
        for (_, id) in sleepers.into_iter().take(d.stir_most) {
            self.start_hunting(id, true, events);
        }
        if let Some(alarm) = self.alarm_x100.get_mut(here.level) {
            *alarm += d.stir_alarm * 100;
        }
    }

    /// A plan of the halls round about: what it shows is remembered as
    /// if seen, and its doors are found.
    fn keepers_plan(&mut self, events: &mut Vec<Event>) {
        let d = rules();
        let here = self.player().pos;
        let zone = self.zone_at(here);
        let reach = d.map_reach as i32;
        let level = here.level;
        let (mut shown, mut doors) = (0, 0);
        for y in here.y - reach..=here.y + reach {
            for x in here.x - reach..=here.x + reach {
                let pos = GridPos::new(level, x, y);
                let map = &self.levels[level];
                if !map.in_bounds(x, y) || (zone != 0 && self.zone_at(pos) != zone) {
                    continue;
                }
                // Floor, and the wall that bounds it.
                let near_floor = (-1..=1).any(|dy| {
                    (-1..=1).any(|dx| {
                        map.in_bounds(x + dx, y + dy) && map.tile(x + dx, y + dy).is_walkable()
                    })
                });
                if !near_floor {
                    continue;
                }
                if !map.is_remembered(x, y) {
                    shown += 1;
                }
                self.levels[level].remember_at(x, y);
                let hidden: Vec<StructureId> = self.levels[level]
                    .cell(x, y)
                    .map(|c| c.structures.clone())
                    .unwrap_or_default();
                for s in hidden {
                    let st = &mut self.structures[s.0 as usize];
                    if st.hidden && !st.gone && st.kind == StructureKind::SecretDoor {
                        st.hidden = false;
                        st.kind = StructureKind::Door;
                        doors += 1;
                    }
                }
            }
        }
        say(
            events,
            match (shown, doors) {
                (0, 0) => "It shows you nothing you had not walked already.".to_string(),
                (_, 0) => "You know the halls round about now as if you had walked them. It marks no door you had missed.".to_string(),
                (_, 1) => "You know the halls round about now as if you had walked them, and one door in them that passes for wall.".to_string(),
                (_, n) => format!("You know the halls round about now as if you had walked them, and {n} doors in them that pass for wall."),
            },
        );
    }

    /// The name of a barrow lord, or the thing it fears: the nearest
    /// lord of which there is still something to learn. False when
    /// there is none.
    fn lord_secret(&mut self, events: &mut Vec<Event>) -> bool {
        let here = self.player().pos;
        let pick = self
            .lords
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.slain && !l.sealed && !(l.name_known && l.known))
            .min_by_key(|(_, l)| {
                (
                    l.home.level != here.level,
                    l.home.distance(GridPos::new(l.home.level, here.x, here.y)),
                )
            })
            .map(|(i, _)| i);
        let Some(i) = pick else {
            return false;
        };
        let name = self.lords[i].name.clone();
        let lines = &text().lore.testaments.boss_secret;
        let line = self.line_of(lines).replace("{boss}", &name);
        say(events, line);
        let lord = &mut self.lords[i];
        lord.name_known = true;
        lord.known = true;
        let saying = lord.bane.saying();
        say(events, format!("Of {name} you know this now: {saying}."));
        true
    }

    /// Whether a stone has something to read on it that has not been.
    pub fn can_read_stone(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        matches!(st.kind, StructureKind::Tablet | StructureKind::Fresco)
            && !st.gone
            && !st.hidden
            && !self.lore.stones.contains(&id)
            && self.puzzle_of(id).is_none()
            && !self.lords.iter().any(|l| l.testament == Some(id))
    }

    /// Reads a tablet or a painted wall, once.
    pub(crate) fn read_stone(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        if !self.can_read_stone(id) || !self.player().pos.is_adjacent(self.structure(id).pos) {
            say(events, "There is nothing more to read there.");
            return cost::FREE;
        }
        let result = self.lore_check(Difficulty::Standard, events);
        if !result.success && !result.fumble {
            // It can be tried again: the stone is going nowhere.
            say(
                events,
                "You follow the rows with a finger and lose the thread of them. The old tongue will not come.",
            );
            return d.stone_turns * cost::STEP;
        }
        self.lore.stones.push(id);
        if result.fumble {
            say(
                events,
                "You read it wrong, and confidently, and have rubbed half the paint off with your thumb before you see it. There is nothing to be had from it now.",
            );
            return d.stone_turns * cost::STEP;
        }
        // Whether this stone carries lore was settled when it was cut.
        let carries = (self.sealed_roll(ItemId(id.0)) * 5) as u32 <= d.stone_percent;
        let at = self.structure(id).pos;
        if !(carries && self.find_fragment(true, events)) && !self.gaze_told_by_stone(at, events) {
            let lines = &text().lore.inscriptions;
            let dead = &text().dead_given;
            let who = dead[id.0 as usize % dead.len()].clone();
            let epithets = &text().dead_epithets;
            let epithet = epithets[id.0 as usize % epithets.len()].clone();
            let line = lines[id.0 as usize % lines.len()]
                .replace("{dead}", &who)
                .replace("{epithet}", &epithet)
                .replace("{lineage}", "of the old line")
                .replace("{rank}", "of some standing")
                .replace("{goods}", "cup");
            say(events, format!("It reads: \"{line}\""));
        }
        d.stone_turns * cost::STEP
    }

    /// What passing turns do to what a testament left behind.
    pub(crate) fn lore_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        if self.lore.blind_until != 0 && self.lore.blind_until <= now {
            self.lore.blind_until = 0;
            say(events, "The grey goes out of your eyes. You can see again.");
        }
        if self.lore.weak_until != 0 && self.lore.weak_until <= now {
            self.lore.weak_until = 0;
            let back = self.lore.weak_pool;
            self.lore.weak_pool = 0;
            let health = &mut self.player_mut().health;
            health.pool_lost = (health.pool_lost - back).max(0);
            say(events, "The weight goes out of your arms.");
        }
    }

    /// How much less a rise of dread is for one who is blessed.
    pub(crate) fn blessing_eases(&self) -> i32 {
        if self.lore.blessed {
            rules().blessing_eases
        } else {
            0
        }
    }

    /// Back in camp: a blessing was for the one expedition.
    pub(crate) fn lore_home(&mut self) {
        self.lore.blessed = false;
    }

    /// The witch takes a curse off, the oldest first. False when there
    /// is none.
    pub(crate) fn lift_curse(&mut self, events: &mut Vec<Event>) -> bool {
        if self.lore.cursed.is_empty() {
            return false;
        }
        let skill = self.lore.cursed.remove(0);
        let was = self.player().character.skill(skill);
        let now = (was + 1).min(MAX_RATING);
        self.player_mut().character.set_skill(skill, now, i32::MAX);
        say(
            events,
            format!(
                "She has you hold a pebble in your mouth and says the thing backwards. Something lets go. Your {} is {now} again.",
                skill.name()
            ),
        );
        true
    }

    /// The journal, oldest first: each piece's title and words.
    pub fn journal(&self) -> Vec<(String, String)> {
        self.raid_pages()
            .chain(self.crew_pages())
            .chain(self.lore.journal.iter().filter_map(|id| {
                text()
                    .lore
                    .fragments
                    .iter()
                    .find(|f| &f.id == id)
                    .map(|f| (f.title.clone(), f.text.clone()))
                    .or_else(|| World::story_entry(id))
                    .or_else(|| crate::threads::entry(id))
                    .or_else(|| crate::talk::entry(id))
                    .or_else(|| crate::gate::entry(id))
            }))
            .collect()
    }

    /// What is known of the Wyrm's true name, with a dash for each part
    /// that is not.
    pub fn wyrm_name(&self) -> String {
        text()
            .wyrm_name_parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                if self.lore.name_parts.contains(&(i as u8)) {
                    part.as_str()
                } else {
                    "-"
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The state of the looter's reading in a line, for a test script.
    pub fn lore_line(&self) -> String {
        let l = &self.lore;
        let sealed = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == ItemKind::Testament && !self.item(*i).read)
            .count();
        format!(
            "journal {}; name {}; sealed {sealed}; judged {}; stones {}; cursed {}; blind {}; weak {}; blessed {}",
            l.journal.len(),
            self.wyrm_name(),
            l.judged.len(),
            l.stones.len(),
            l.cursed.len(),
            self.blinded(),
            l.weak_until > self.turn(),
            l.blessed
        )
    }

    /// Puts a testament of a given roll in the looter's pack, for a
    /// test script: one is made until its seal holds that number.
    pub fn hand_testament(&mut self, roll: i32) -> Option<ItemId> {
        for _ in 0..400 {
            let id = self.hand(
                crate::loot::Find::plain(ItemKind::Testament),
                &mut Vec::new(),
            )?;
            if self.sealed_roll(id) == roll {
                return Some(id);
            }
            self.destroy_item(id);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::camp::{Deal, Trader};
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    const HALL: &[&str] = &[
        "###############",
        "#.............#",
        "#@............#",
        "#.............#",
        "###############",
    ];

    fn hall() -> World {
        let mut w = World::from_rows(HALL, Background::Sorcerer, 3);
        w.no_wandering = true;
        w.player_mut().dread = 0;
        w
    }

    #[test]
    fn the_table_runs_from_a_curse_to_a_lesson() {
        let want = [
            (1, Fate::Curse),
            (2, Fate::Curse),
            (3, Fate::Affliction),
            (5, Fate::Affliction),
            (6, Fate::Stir),
            (7, Fate::Stir),
            (8, Fate::Dust),
            (10, Fate::Dust),
            (11, Fate::Fragment),
            (13, Fate::Fragment),
            (14, Fate::Map),
            (15, Fate::Map),
            (16, Fate::Secret),
            (17, Fate::Secret),
            (18, Fate::Blessing),
            (19, Fate::Blessing),
            (20, Fate::Lesson),
        ];
        for (roll, fate) in want {
            assert_eq!(Fate::of(roll), fate, "a roll of {roll}");
        }
    }

    #[test]
    fn seals_hold_every_number_about_as_often() {
        let w = hall();
        let mut counts = [0u32; 21];
        for id in 0..20_000 {
            let roll = w.sealed_roll(ItemId(id));
            assert!((1..=20).contains(&roll));
            assert_eq!(roll, w.sealed_roll(ItemId(id)), "it does not change");
            counts[roll as usize] += 1;
        }
        for (roll, n) in counts.iter().enumerate().skip(1) {
            assert!(
                (850..=1150).contains(n),
                "{roll} came up {n} times in 20000"
            );
        }
    }

    #[test]
    fn a_seal_read_with_lore_says_which_way_it_leans() {
        for (roll, dice_are, omen, says) in [
            (2, (6, 5), Omen::Bad, true),
            (19, (6, 5), Omen::Good, true),
            (9, (6, 5), Omen::Plain, true),
            (19, (1, 2), Omen::Unread, false),
        ] {
            let mut w = hall();
            let id = w.hand_testament(roll).expect("a testament of that roll");
            let rows = w.testament_rows();
            assert!(rows.iter().any(|r| r.act == Action::Judge(id)));
            assert!(rows.iter().any(|r| r.act == Action::ReadTestament(id)));
            dice(&mut w, dice_are);
            let before = w.turn();
            let said = messages(&w.perform(Action::Judge(id)));
            assert_eq!(w.turn() - before, 3);
            assert_eq!(w.lore.judged, vec![(id, omen)], "{said}");
            assert_eq!(!said.contains("make nothing of it"), says, "{said}");
            // Looked over once, and still sealed.
            assert!(!w.item(id).read);
            assert!(!w
                .testament_rows()
                .iter()
                .any(|r| r.act == Action::Judge(id)));
            let said = messages(&w.perform(Action::Judge(id)));
            assert!(said.contains("already"), "{said}");
        }
    }

    #[test]
    fn lore_in_the_reading_moves_the_roll() {
        // A seal of 10 is dust; read well it is 12, a piece of the story.
        let mut w = hall();
        let id = w.hand_testament(10).unwrap();
        dice(&mut w, (5, 5));
        let said = messages(&w.perform(Action::ReadTestament(id)));
        assert_eq!(w.lore.journal.len(), 1, "{said}");
        assert!(said.contains("It is in your journal"), "{said}");
        // Read badly it stays dust.
        let mut w = hall();
        let id = w.hand_testament(10).unwrap();
        dice(&mut w, (2, 1));
        w.perform(Action::ReadTestament(id));
        assert!(w.lore.journal.is_empty());
        // A fumble drags a blank down to an affliction.
        let mut w = hall();
        let id = w.hand_testament(8).unwrap();
        dice(&mut w, (1, 1));
        let dread = w.player().dread;
        w.perform(Action::ReadTestament(id));
        assert!(w.lore.blind_until > 0 || w.lore.weak_until > 0 || w.player().dread > dread);
    }

    #[test]
    fn a_read_testament_is_worth_half_and_cannot_be_read_again() {
        let mut w = hall();
        let id = w.hand_testament(9).unwrap();
        let sealed = w.item(id).value();
        assert_eq!(sealed, 300);
        let before = w.turn();
        w.perform(Action::ReadTestament(id));
        assert_eq!(w.turn() - before, 5);
        assert!(w.item(id).read);
        assert_eq!(w.item(id).value(), sealed / 2);
        assert_eq!(w.item(id).display_name(), "testament, read");
        assert!(w.testament_rows().is_empty());
        let said = messages(&w.perform(Action::ReadTestament(id)));
        assert!(said.contains("no sealed testament"), "{said}");
    }

    #[test]
    fn a_curse_takes_a_point_of_a_skill_until_the_witch_lifts_it() {
        let mut w = hall();
        let before = w.player().character.clone();
        let mut events = Vec::new();
        w.testament_result(Fate::Curse, &mut events);
        let said = messages(&events);
        assert!(said.contains("Cursed: your"), "{said}");
        let skill = w.lore.cursed[0];
        assert_eq!(
            w.player().character.skill(skill),
            before.skill(skill) - 1,
            "{said}"
        );
        assert!(w.player().dread > 0, "a cursed testament is 2 dread");
        // The witch does not offer it to one who cannot pay.
        assert!(w.lift_curse(&mut Vec::new()));
        assert_eq!(w.player().character, before);
        assert!(w.lore.cursed.is_empty());
        assert!(!w.lift_curse(&mut Vec::new()));
    }

    #[test]
    fn blindness_is_darkness_in_the_light_and_passes() {
        let mut w = hall();
        let torch = w
            .spawn_item(
                ItemKind::Torch,
                crate::entity::ItemLocation::Ground(at(1, 2)),
            )
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
        assert!(w.sight_modifier().is_none());
        w.lore.blind_until = w.turn() + 3;
        assert!(w.blinded());
        let m = w.sight_modifier().expect("blind in the light");
        assert_eq!((m.label.as_str(), m.value), ("blinded", -3));
        let mut said = String::new();
        for _ in 0..4 {
            said += &messages(&w.perform(Action::Wait));
        }
        assert!(said.contains("You can see again"), "{said}");
        assert!(!w.blinded() && w.sight_modifier().is_none());
    }

    #[test]
    fn weakness_takes_stamina_from_the_pool_and_gives_it_back() {
        let mut w = hall();
        let pool = w.player().stamina_max();
        w.lore.weak_until = w.turn() + 2;
        w.lore.weak_pool = 4;
        w.player_mut().health.pool_lost += 4;
        assert_eq!(w.player().stamina_max(), pool - 4);
        let mut said = String::new();
        for _ in 0..3 {
            said += &messages(&w.perform(Action::Wait));
        }
        assert!(said.contains("goes out of your arms"), "{said}");
        assert_eq!(w.player().stamina_max(), pool);
        assert_eq!(w.lore.weak_pool, 0);
    }

    #[test]
    fn the_dead_nearby_get_up_when_a_summons_is_read() {
        let mut w = hall();
        let ids: Vec<ActorId> = [(8, 1), (9, 2), (10, 3), (12, 2)]
            .into_iter()
            .map(|(x, y)| {
                w.spawn_actor(crate::actor::ActorKind::BoneWalker, at(x, y))
                    .unwrap()
            })
            .collect();
        assert!(ids.iter().all(|i| w.actor(*i).mind.state == State::Dormant));
        let mut events = Vec::new();
        w.testament_result(Fate::Stir, &mut events);
        let up = ids
            .iter()
            .filter(|i| w.actor(**i).mind.state != State::Dormant)
            .count();
        assert_eq!(up, 3, "three of the four, the nearest");
        assert_eq!(w.actor(ids[3]).mind.state, State::Dormant);
    }

    #[test]
    fn a_keepers_plan_shows_the_halls_and_their_hidden_doors() {
        let mut w = World::from_rows(
            &[
                "###############",
                "#......#......#",
                "#@.....#......#",
                "#......#......#",
                "###############",
            ],
            Background::Sorcerer,
            3,
        );
        let door = w.spawn_structure(StructureKind::SecretDoor, at(7, 2));
        w.structures[door.0 as usize].hidden = true;
        w.levels[1].set_tile(7, 2, crate::tile::Tile::EarthFloor);
        assert!(!w.is_remembered(at(12, 2)));
        let mut events = Vec::new();
        w.testament_result(Fate::Map, &mut events);
        let said = messages(&events);
        assert!(
            said.contains("one door in them that passes for wall"),
            "{said}"
        );
        assert!(w.is_remembered(at(12, 2)) && w.is_remembered(at(14, 4)));
        let st = w.structure(door);
        assert!(!st.hidden && st.kind == StructureKind::Door);
    }

    #[test]
    fn a_blessing_eases_dread_until_the_looter_is_home() {
        let mut w = hall();
        let mut events = Vec::new();
        w.testament_result(Fate::Blessing, &mut events);
        assert!(w.lore.blessed);
        w.add_dread(1, &mut events);
        assert_eq!(w.player().dread, 0, "a rise of one is none");
        w.add_dread(3, &mut events);
        assert_eq!(w.player().dread, 2);
        w.lore_home();
        assert!(!w.lore.blessed);
        w.add_dread(1, &mut events);
        assert_eq!(w.player().dread, 3);
    }

    #[test]
    fn a_lesson_is_a_point_of_a_skill_for_good() {
        let mut w = hall();
        let before = w.player().character.clone();
        let mut events = Vec::new();
        w.testament_result(Fate::Lesson, &mut events);
        let more: Vec<Skill> = Skill::ALL
            .into_iter()
            .filter(|s| w.player().character.skill(*s) == before.skill(*s) + 1)
            .collect();
        assert_eq!(more.len(), 1, "{}", messages(&events));
        assert!(w.lore.cursed.is_empty());
    }

    #[test]
    fn the_story_comes_in_order_and_each_piece_once() {
        let mut w = hall();
        let carried = text()
            .lore
            .fragments
            .iter()
            .filter(|f| !f.medium.is_stone() && f.act == 1)
            .count();
        assert!(carried >= 3);
        let mut events = Vec::new();
        for _ in 0..carried {
            assert!(w.find_fragment(false, &mut events));
        }
        // A shallow place has no more to give of what is carried.
        assert!(!w.find_fragment(false, &mut events));
        assert_eq!(w.lore.journal.len(), carried);
        let mut seen = w.lore.journal.clone();
        seen.dedup();
        assert_eq!(seen.len(), carried);
        assert_eq!(w.journal().len(), carried);
        // No bracket of a term is left unfilled in what is shown.
        for (title, words) in w.journal() {
            assert!(
                !title.contains('[') && !words.contains('['),
                "{title}: {words}"
            );
        }
    }

    #[test]
    fn every_part_of_the_name_is_in_some_piece() {
        let parts = text().wyrm_name_parts.len();
        assert!(parts >= 3);
        for part in 0..parts as u8 {
            assert!(
                text()
                    .lore
                    .fragments
                    .iter()
                    .any(|f| f.name_part == Some(part)),
                "no piece of the story carries part {part}"
            );
        }
        let w = hall();
        assert_eq!(w.wyrm_name().split(' ').count(), parts);
        assert!(w.wyrm_name().chars().all(|c| c == '-' || c == ' '));
    }

    #[test]
    fn a_stone_is_read_once_and_a_failure_may_be_tried_again() {
        let mut w = hall();
        let stone = w.spawn_structure(StructureKind::Tablet, at(2, 1));
        let read = (InteractionTarget::Structure(stone), Interaction::Read);
        assert!(w.interactions_at(at(2, 1)).contains(&read));
        dice(&mut w, (1, 2));
        let said = messages(&w.perform(Action::Interact(read.0, read.1)));
        assert!(said.contains("will not come"), "{said}");
        assert!(w.can_read_stone(stone));
        dice(&mut w, (6, 5));
        let before = w.turn();
        let said = messages(&w.perform(Action::Interact(read.0, read.1)));
        assert_eq!(w.turn() - before, 5);
        assert!(
            said.contains("It reads:") || said.contains("journal"),
            "{said}"
        );
        assert!(!w.can_read_stone(stone));
        assert!(!w.interactions_at(at(2, 1)).contains(&read));
    }

    #[test]
    fn about_a_third_of_stones_carry_lore() {
        let w = hall();
        let carrying = (0..2000)
            .filter(|i| (w.sealed_roll(ItemId(*i)) * 5) as u32 <= rules().stone_percent)
            .count();
        assert!((600..=800).contains(&carrying), "{carrying} of 2000");
    }

    #[test]
    fn the_veiled_buyer_pays_in_full_for_an_unbroken_seal() {
        let mut w = hall();
        let sealed = w.hand_testament(9).unwrap();
        let read = w.hand_testament(9).unwrap();
        w.items[read.0 as usize].read = true;
        let bids = w.bids(Trader::Patron);
        assert_eq!(bids.len(), 1);
        assert_eq!((bids[0].0, bids[0].1), (sealed, 300));
        // The witch asks her price for a curse, and only of the cursed.
        assert_eq!(Deal::LiftCurse.trader(), Trader::Witch);
    }
}
