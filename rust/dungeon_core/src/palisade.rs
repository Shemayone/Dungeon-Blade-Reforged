//! The palisade. A new camp has none. From the third day a crew digs it in
//! round the camp, a part a day, beginning at the south gate, and the
//! looter may take a shift with them for a silver piece or bring stakes.
//!
//! What the crew has got done follows from the hours of daylight alone, so
//! it goes on while the looter is away. The record goes with the looter, as
//! [`crate::settlement::Settlement`] does, and each field's copy of the camp
//! has as many stakes set in it as the record says.

use std::sync::{LazyLock, OnceLock};

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::camp::{silver, Prop, Stage};
use crate::data::data;
use crate::entity::{ItemKind, StructureKind};
use crate::geom::GridPos;
use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::world::{Event, Interaction, InteractionTarget, World};

const WHOLE_DAY: u64 = DAY_TURNS + NIGHT_TURNS;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shift {
    pub turns: u32,
    pub pays: u32,
    pub stakes: u32,
    pub stamina: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brought {
    pub pays: u32,
    pub saves: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub from_day: u32,
    pub a_stake: u32,
    pub a_stake_grown: u32,
    pub part: usize,
    pub shift: Shift,
    pub brought: Brought,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Talk {
    before: String,
    during: String,
    after: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    work: String,
    bring: String,
    work_note: String,
    bring_note: String,
    done: String,
    not_yet: String,
    late: String,
    tired: String,
    hurt: String,
    fight: String,
    worked: Vec<String>,
    closed: String,
    brought: String,
    part_news: String,
    done_news: String,
    talk: Talk,
    pub name: String,
    pub forewoman: String,
    stretch: String,
}

pub static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/palisade.ron",
        include_str!("../../../data/palisade.ron"),
        |s| {
            let r: Rules = ron::from_str(s).map_err(|e| format!("data/palisade.ron: {e}"))?;
            if r.a_stake_grown == 0
                || r.a_stake < r.a_stake_grown
                || r.part == 0
                || r.from_day == 0
                || u64::from(r.shift.turns) > DAY_TURNS
            {
                return Err("data/palisade.ron: check the turns".into());
            }
            Ok(r)
        },
    )
});

pub static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/palisade.ron",
        include_str!("../../../data/text/palisade.ron"),
        |s| ron::from_str(s).map_err(|e| format!("data/text/palisade.ron: {e}")),
    )
});

/// What the looter can do for the palisade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaleAct {
    /// Take a shift.
    Work,
    /// Hand over the stakes they carry.
    Bring,
}

impl PaleAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Work => &WORDS.work,
            Self::Bring => &WORDS.bring,
        }
    }
}

/// How far the palisade has got.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palisade {
    /// Turns of one crew's work done on it, [`Rules::a_stake`] to a stake.
    work: u32,
    /// The turn up to which the crew's work is counted.
    seen: u64,
    /// The stakes the camp was last told of.
    told: u32,
    /// Shifts the looter has worked.
    shifts: u32,
}

/// Where every stake goes, in the order they are set: from the south gate, a
/// part to the west of it and a part to the east by turns, until both ends
/// stand in the marsh.
pub fn order() -> &'static [(i32, i32)] {
    static ORDER: OnceLock<Vec<(i32, i32)>> = OnceLock::new();
    ORDER.get_or_init(|| {
        let rows = &data().camp.map;
        let all: Vec<(i32, i32)> = rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.bytes()
                    .enumerate()
                    .filter(|(_, ch)| *ch == b'#')
                    .map(move |(x, _)| (x as i32, y as i32))
            })
            .collect();
        // The camp is half a circle with its straight side to the marsh.
        let middle = (
            crate::camp_land::HEART.0 as f32,
            crate::camp_land::HEART.1 as f32 - 26.,
        );
        let gate = data().camp.signpost().map_or(middle.0, |(x, _)| x as f32);
        let angle = |&(x, y): &(i32, i32)| {
            let (dx, dy) = (x as f32 - middle.0, y as f32 - middle.1);
            (dy.atan2(dx) * 1000.) as i32
        };
        let (mut west, mut east): (Vec<_>, Vec<_>) =
            all.into_iter().partition(|(x, _)| (*x as f32) < gate);
        west.sort_by_key(|p| (angle(p).rem_euclid(6283), *p));
        east.sort_by_key(|p| (std::cmp::Reverse(angle(p)), *p));
        let part = RULES.part;
        let mut out = Vec::with_capacity(west.len() + east.len());
        let (mut w, mut e) = (west.chunks(part), east.chunks(part));
        loop {
            let (a, b) = (w.next(), e.next());
            if a.is_none() && b.is_none() {
                return out;
            }
            out.extend(a.into_iter().chain(b).flatten().copied());
        }
    })
}

/// The turns of daylight up to a turn.
fn light_until(turn: u64) -> u64 {
    turn / WHOLE_DAY * DAY_TURNS + turn_of_day(turn).min(DAY_TURNS)
}

impl World {
    /// The stakes that stand, and how many there will be.
    pub fn palisade(&self) -> (usize, usize) {
        let all = order().len();
        let n = if self.camp_stage() >= Stage::Town || self.settlement.inherited > 0 {
            all
        } else {
            ((self.pales.work / RULES.a_stake) as usize).min(all)
        };
        (n, all)
    }

    /// The places of the part in hand that have no stake yet, the next one
    /// first, once the work has begun.
    pub fn palisade_trench(&self) -> &'static [(i32, i32)] {
        let (n, all) = self.palisade();
        if n == all || self.day() + 1 < RULES.from_day {
            return &[];
        }
        &order()[n..((n / RULES.part + 1) * RULES.part).min(all)]
    }

    /// Whether the crew is at work on it at this hour.
    pub fn palisade_crew(&self) -> bool {
        !self.palisade_trench().is_empty() && turn_of_day(self.turn()) < DAY_TURNS
    }

    /// Counts what the crew has done since it was last counted, and sets the
    /// stakes that are up.
    pub(crate) fn palisade_turn(&mut self) {
        let start = u64::from(RULES.from_day - 1) * WHOLE_DAY;
        let from = self.pales.seen.max(start);
        let now = self.turn();
        if now > from {
            let hours = (light_until(now) - light_until(from)) as u32;
            let gangs = if self.camp_stage() >= Stage::Palisade {
                RULES.a_stake / RULES.a_stake_grown
            } else {
                1
            };
            self.palisade_work(hours * gangs);
        }
        self.pales.seen = self.pales.seen.max(now);
        self.raise_palisade();
    }

    fn palisade_work(&mut self, turns: u32) {
        let most = order().len() as u32 * RULES.a_stake;
        self.pales.work = (self.pales.work + turns).min(most);
    }

    /// Stands the whole of it round a camp that had it before it was built
    /// part by part.
    pub(crate) fn finish_palisade(&mut self) {
        self.palisade_work(u32::MAX / 2);
        self.pales.told = order().len() as u32;
        self.raise_palisade();
    }

    /// A game from before the palisade went up part by part: what stood
    /// stands, and what did not is begun now.
    pub(crate) fn adopt_palisade(&mut self) {
        self.pales.seen = self.turn();
        if self.camp_stage() >= Stage::Palisade
            || self.settlement.palisade.is_some()
            || self.settlement.inherited > 0
        {
            self.finish_palisade();
        }
    }

    /// Sets every stake that is up into the camp of this world. Safe to call
    /// again: a stake already standing is left.
    pub(crate) fn raise_palisade(&mut self) {
        let Some(level) = self.camp.level else {
            return;
        };
        let (n, _) = self.palisade();
        for &(x, y) in &order()[..n] {
            let pos = GridPos::new(level, x, y);
            let stands = self.levels[level].cell(x, y).is_none_or(|c| {
                c.structures.iter().any(
                    |s| matches!(self.structure(*s).kind, StructureKind::Prop(p) if p.is_stake()),
                )
            });
            // Nobody is walled into it.
            if stands || self.actor_at(pos).is_some() {
                continue;
            }
            let rows = &data().camp.map;
            let stake = |x: i32, y: i32| {
                rows.get(y as usize)
                    .and_then(|r| r.as_bytes().get(x as usize))
                    == Some(&b'#')
            };
            let across = stake(x - 1, y) || stake(x + 1, y);
            let down = stake(x, y - 1) || stake(x, y + 1);
            let kind = match (across, down) {
                (true, true) => Prop::PalisadeCorner,
                (false, true) => Prop::PalisadeV,
                _ => Prop::PalisadeH,
            };
            self.spawn_structure(StructureKind::Prop(kind), pos);
        }
    }

    /// In the morning the camp hears what has been built.
    pub(crate) fn palisade_news(&mut self, events: &mut Vec<Event>) {
        let (n, all) = self.palisade();
        let part = RULES.part as u32;
        let told = self.pales.told;
        let whole = if n == all {
            all as u32
        } else {
            n as u32 / part * part
        };
        if whole <= told {
            return;
        }
        self.pales.told = whole;
        let line = if n == all {
            WORDS.done_news.clone()
        } else {
            WORDS
                .part_news
                .replace("{n}", &n.to_string())
                .replace("{of}", &all.to_string())
        };
        events.push(Event::Message(line));
    }

    /// What can be done for the palisade at a thing that stands in camp: at
    /// the timber stacked for it.
    pub(crate) fn palisade_acts(&self, pos: GridPos) -> Vec<PaleAct> {
        let timber = self.camp_tile(pos) == Some('E');
        if !timber && self.forewoman() != Some(pos) || self.palisade_trench().is_empty() {
            return Vec::new();
        }
        let mut out = vec![PaleAct::Work];
        if self.carried_count(ItemKind::Stake) > 0 {
            out.push(PaleAct::Bring);
        }
        out
    }

    /// Where the forewoman stands while there is work: by her timber.
    pub fn forewoman(&self) -> Option<GridPos> {
        let level = self.camp.level?;
        let day = turn_of_day(self.turn()) < DAY_TURNS;
        let at = crate::camp_life::forewoman_stand();
        (day && self.at_camp()).then(|| GridPos::new(level, at.0, at.1))
    }

    fn day_in_words(n: u32) -> &'static str {
        [
            "first", "second", "third", "fourth", "fifth", "sixth", "seventh",
        ]
        .get(n as usize - 1)
        .unwrap_or(&"next")
    }

    /// What the forewoman says when spoken to.
    pub(crate) fn forewoman_says(&self) -> String {
        let (n, all) = self.palisade();
        let line = if n == all {
            &WORDS.talk.after
        } else if self.palisade_trench().is_empty() {
            &WORDS.talk.before
        } else {
            &WORDS.talk.during
        };
        line.replace("{n}", &n.to_string())
            .replace("{of}", &all.to_string())
            .replace("{left}", &(all - n).to_string())
            .replace("{day}", Self::day_in_words(RULES.from_day))
    }

    /// Why nobody would take the looter on now, if so.
    fn no_shift(&self) -> Option<String> {
        let (n, all) = self.palisade();
        let left = DAY_TURNS.saturating_sub(turn_of_day(self.turn()));
        if n == all {
            Some(WORDS.done.clone())
        } else if self.palisade_trench().is_empty() {
            Some(
                WORDS
                    .not_yet
                    .replace("{day}", Self::day_in_words(RULES.from_day)),
            )
        } else if self.fight_on {
            Some(WORDS.fight.clone())
        } else if self.player().health.is_bleeding() || self.player().health.is_down() {
            Some(WORDS.hurt.clone())
        } else if left < u64::from(RULES.shift.turns) {
            Some(WORDS.late.clone())
        } else if self.player().stamina < RULES.shift.stamina {
            Some(WORDS.tired.clone())
        } else {
            None
        }
    }

    pub(crate) fn palisade_act(&mut self, act: PaleAct, events: &mut Vec<Event>) -> u32 {
        match act {
            PaleAct::Work => self.take_a_shift(events),
            PaleAct::Bring => self.hand_over_stakes(events),
        }
    }

    fn take_a_shift(&mut self, events: &mut Vec<Event>) -> u32 {
        if let Some(why) = self.no_shift() {
            events.push(Event::Message(why));
            return cost::FREE;
        }
        let shift = &RULES.shift;
        let before = self.palisade().0;
        let day = self.day();
        self.pass_time(shift.turns * cost::STEP, events);
        self.finish_work(day);
        if self.over.is_some() {
            return cost::FREE;
        }
        self.palisade_work(shift.stakes * RULES.a_stake);
        self.palisade_turn();
        let p = self.player_mut();
        p.stamina = (p.stamina - shift.stamina).max(0);
        self.earn(shift.pays, events);
        let line = &WORDS.worked[self.pales.shifts as usize % WORDS.worked.len()];
        self.pales.shifts += 1;
        let (n, all) = self.palisade();
        events.push(Event::Message(
            line.replace("{stakes}", &(n - before).to_string()),
        ));
        events.push(Event::Paid);
        if n == all {
            self.pales.told = all as u32;
            events.push(Event::Message(WORDS.closed.clone()));
        }
        // The hours went by with the work itself.
        cost::FREE
    }

    fn hand_over_stakes(&mut self, events: &mut Vec<Event>) -> u32 {
        let (n, all) = self.palisade();
        let need = (((all - n) as u32 * RULES.a_stake).saturating_sub(1) / RULES.brought.saves) + 1;
        let give = self.carried_count(ItemKind::Stake).min(need);
        if n == all || give == 0 {
            events.push(Event::Message(WORDS.done.clone()));
            return cost::FREE;
        }
        self.spend(ItemKind::Stake, give);
        self.palisade_work(give * RULES.brought.saves);
        self.palisade_turn();
        let pay = give * RULES.brought.pays;
        self.earn(pay, events);
        events.push(Event::Message(
            WORDS
                .brought
                .replace("{pay}", &silver(pay))
                .replace("{n}", &ItemKind::Stake.counted(give)),
        ));
        events.push(Event::Paid);
        cost::STEP
    }

    /// The note beside a line of the menu.
    pub fn palisade_note(&self, act: PaleAct) -> String {
        match act {
            PaleAct::Work => WORDS.work_note.clone(),
            PaleAct::Bring => {
                let n = self.carried_count(ItemKind::Stake);
                WORDS
                    .bring_note
                    .replace("{n}", &n.to_string())
                    .replace("{pay}", &silver(n * RULES.brought.pays))
            }
        }
    }

    /// What the pointer says of a stake or of the works.
    pub fn palisade_name(&self, pos: GridPos) -> Option<String> {
        let (n, all) = self.palisade();
        match self.camp_tile(pos)? {
            '#' if self.palisade_trench().contains(&(pos.x, pos.y)) => Some(WORDS.name.clone()),
            '#' if n > 0 && order()[..n].contains(&(pos.x, pos.y)) => Some(
                WORDS
                    .stretch
                    .replace("{n}", &n.to_string())
                    .replace("{of}", &all.to_string()),
            ),
            _ => None,
        }
    }

    /// For the test scripts: "day" counts a whole day of the crew's work,
    /// "stakes 4" puts stakes in the pack, and a number sets that many.
    pub fn qa_palisade(&mut self, what: &str) {
        if let Some(n) = what.strip_prefix("stakes ").and_then(|n| n.parse().ok()) {
            self.hand_some(ItemKind::Stake, n, &mut Vec::new());
        } else if let Ok(n) = what.parse::<u32>() {
            self.pales.work = 0;
            self.palisade_work(n * RULES.a_stake);
            self.raise_palisade();
        } else if what == "day" {
            self.palisade_work(DAY_TURNS as u32);
            self.raise_palisade();
        }
    }
}

/// The palisade's things as something to be used.
pub(crate) fn offers(
    world: &World,
    target: InteractionTarget,
    pos: GridPos,
) -> impl Iterator<Item = (InteractionTarget, Interaction)> {
    world
        .palisade_acts(pos)
        .into_iter()
        .map(move |act| (target, Interaction::Palisade(act)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::schedule::TURN;

    fn camp() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(30);
        w.no_wandering = true;
        w
    }

    fn morning(w: &mut World, day: u32) {
        w.qa_clock_to(u64::from(day - 1) * WHOLE_DAY + 60);
        w.palisade_turn();
        let p = w.forewoman().expect("she is up").offset(0, 1);
        w.player_mut().pos = p;
        w.refresh_sight();
    }

    fn standing(w: &World) -> usize {
        w.structures
            .iter()
            .filter(|s| {
                !s.gone
                    && Some(s.pos.level) == w.camp.level
                    && matches!(s.kind, StructureKind::Prop(p) if p.is_stake())
            })
            .count()
    }

    #[test]
    fn every_stake_is_set_once_and_from_the_gate_outwards() {
        let all = order();
        let mut seen = std::collections::HashSet::new();
        assert!(all.iter().all(|p| seen.insert(*p)));
        let gate = data().camp.signpost().unwrap();
        let far = |p: &(i32, i32)| (p.0 - gate.0).abs() + (p.1 - gate.1).abs();
        assert!(far(&all[0]) < 12 && far(&all[RULES.part]) < 12);
        assert!(far(all.last().unwrap()) > 30);
        // Each part is one piece of the wall, but for one with the end of
        // both sides in it.
        let broken = |part: &[(i32, i32)]| {
            part.windows(2)
                .any(|w| (w[0].0 - w[1].0).abs().max((w[0].1 - w[1].1).abs()) > 10)
        };
        assert!(all.chunks(RULES.part).filter(|p| broken(p)).count() <= 1);
    }

    #[test]
    fn a_part_goes_up_every_day_from_the_third() {
        let mut w = camp();
        for day in 1..=RULES.from_day {
            morning(&mut w, day);
            assert_eq!(w.palisade().0, 0);
        }
        assert!(w.palisade_crew());
        morning(&mut w, 2 + RULES.from_day);
        let two = w.palisade().0;
        assert_eq!(two, 2 * RULES.part);
        assert_eq!(standing(&w), two);
        let (x, y) = order()[0];
        assert!(!w.is_passable(GridPos::new(w.camp.level.unwrap(), x, y)));
        // Twice as fast with more hands, and never more than all of it.
        w.camp.fenced = 2000;
        morning(&mut w, 3 + RULES.from_day);
        assert_eq!(w.palisade().0, 4 * RULES.part);
        morning(&mut w, 60);
        assert_eq!(w.palisade().0, w.palisade().1);
        assert_eq!(standing(&w), order().len());
        assert!(w.palisade_trench().is_empty());
        assert!(w.forewoman_says().contains("know every one"));
    }

    #[test]
    fn a_shift_is_four_hours_for_a_silver_piece() {
        let mut w = camp();
        let act = |w: &World, what| {
            let at = w.forewoman()?;
            w.interactions_at(at)
                .into_iter()
                .find(|(_, i)| *i == Interaction::Palisade(what))
        };
        morning(&mut w, 1);
        assert_eq!(act(&w, PaleAct::Work), None, "there is no timber yet");
        morning(&mut w, RULES.from_day);
        let (target, work) = act(&w, PaleAct::Work).expect("she takes hands on");
        let (purse, turn, stakes) = (w.funds(), w.turn(), w.palisade().0);
        w.player_mut().stamina = w.player().stamina_max();
        w.perform(Action::Interact(target, work));
        assert_eq!(w.funds(), purse + 10);
        assert_eq!(w.turn(), turn + 1440);
        // Six of the looter's own and what the crew did meanwhile.
        assert!((stakes + 10..=stakes + 11).contains(&w.palisade().0));
        // Too late in the day for a second and a third.
        w.time += 1200 * TURN;
        let purse = w.funds();
        let (target, work) = act(&w, PaleAct::Work).unwrap();
        let events = w.perform(Action::Interact(target, work));
        assert!(events.contains(&Event::Message(WORDS.late.clone())));
        assert_eq!(w.funds(), purse);
    }

    #[test]
    fn stakes_brought_are_paid_for_and_save_the_crew_work() {
        let mut w = camp();
        morning(&mut w, RULES.from_day);
        w.hand_some(ItemKind::Stake, 4, &mut Vec::new());
        let (purse, stakes) = (w.funds(), w.palisade().0);
        let at = w.forewoman().unwrap();
        let bring = w
            .interactions_at(at)
            .into_iter()
            .find(|(_, i)| *i == Interaction::Palisade(PaleAct::Bring))
            .expect("she wants them");
        w.perform(Action::Interact(bring.0, bring.1));
        assert_eq!(w.carried_count(ItemKind::Stake), 0);
        assert_eq!(w.funds(), purse + 4 * RULES.brought.pays);
        assert_eq!(w.palisade().0, stakes + 2);
    }
}
