//! Wounds. A looter has no hit points: a stamina pool soaks up grazes and
//! effort, and six wound points fill with real injuries.

use crate::light::{DAY_TURNS, NIGHT_TURNS};
use crate::schedule::TURN;
use crate::world::{Event, World};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
pub(crate) struct RecoveryText {
    healed: String,
    improved: String,
    pub draught: String,
}

pub(crate) static RECOVERY: LazyLock<RecoveryText> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/recovery.ron")).expect("data/text/recovery.ron")
});

/// Where a blow lands.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Location {
    Head,
    Body,
    Legs,
    /// Only on creatures (`melee.rs`): a looter's arms are not told apart
    /// from their body.
    Arms,
}

impl Location {
    /// Where a looter can be wounded.
    pub const ALL: [Location; 3] = [Self::Head, Self::Body, Self::Legs];

    /// From a d6: head on 1, body on 2 to 4, legs on 5 and 6.
    pub fn from_d6(roll: u32) -> Self {
        match roll {
            1 => Self::Head,
            2..=4 => Self::Body,
            _ => Self::Legs,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Body => "body",
            Self::Legs => "legs",
            Self::Arms => "arms",
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Severity {
    Light,
    Serious,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Serious => "serious",
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Self::Light => 1,
            Self::Serious => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Wound {
    pub location: Location,
    pub severity: Severity,
    /// Bandaged or treated: the penalty eases, the wound point stays.
    pub treated: bool,
}

impl Wound {
    /// Penalty to all checks: 1 for an untreated light wound, 2 for an
    /// untreated serious one, 1 for a treated serious one.
    pub fn penalty(&self) -> i32 {
        match (self.severity, self.treated) {
            (Severity::Light, false) => 1,
            (Severity::Light, true) => 0,
            (Severity::Serious, false) => 2,
            (Severity::Serious, true) => 1,
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RecoveryRules {
    bandage_speed: u64,
    serious_days: u64,
}

static RULES: LazyLock<RecoveryRules> = LazyLock::new(|| {
    let rules: RecoveryRules =
        ron::from_str(include_str!("../../../data/recovery.ron")).expect("data/recovery.ron");
    assert!(
        rules.bandage_speed > 1 && rules.serious_days > 0,
        "data/recovery.ron: invalid healing rates"
    );
    rules
});

/// Days a dressed serious wound takes to knit to a light one.
pub(crate) fn serious_days() -> u64 {
    RULES.serious_days
}

const HEALING_TICKS: u64 = (DAY_TURNS + NIGHT_TURNS) * TURN;

fn bandaged_deadline(at: u64, old: u64) -> u64 {
    at.saturating_add(old.saturating_sub(at).div_ceil(RULES.bandage_speed))
        .min(old)
}

fn serious_deadline(at: u64) -> u64 {
    at.saturating_add(HEALING_TICKS.saturating_mul(RULES.serious_days))
}

impl World {
    /// Version 65 dated every light wound at the untreated rate. Apply
    /// the new rate once on upgrade, keeping the time already earned.
    pub(crate) fn restore_treatment(&mut self, version: u32) {
        if version == 65 {
            let wounds = &self.actors[crate::ActorId::PLAYER.0 as usize].health.wounds;
            for (w, due) in wounds.iter().zip(&mut self.recovery) {
                if w.severity == Severity::Light && w.treated {
                    *due = due.map(|old| bandaged_deadline(self.time, old));
                }
            }
        }
        self.start_recovery();
    }

    /// Fill missing deadlines, including for injuries in older saves.
    /// Reading the clock again must never speed up or delay a dressing.
    pub(crate) fn start_recovery(&mut self) {
        let wounds = &self.actors[crate::ActorId::PLAYER.0 as usize].health.wounds;
        self.recovery.resize(wounds.len(), None);
        for (wound, due) in wounds.iter().zip(&mut self.recovery) {
            if wound.severity == Severity::Serious && !wound.treated {
                *due = None;
            } else if due.is_none() {
                *due = Some(match wound.severity {
                    Severity::Serious => serious_deadline(self.time),
                    Severity::Light if wound.treated => self
                        .time
                        .saturating_add(HEALING_TICKS.div_ceil(RULES.bandage_speed)),
                    Severity::Light => self.time.saturating_add(HEALING_TICKS),
                });
            }
        }
    }

    pub(crate) fn treat_wound(&mut self, index: usize) {
        self.start_recovery();
        let at = self.time;
        let wound = &mut self.player_mut().health.wounds[index];
        if !wound.treated {
            wound.treated = true;
            self.recovery[index] = match wound.severity {
                Severity::Light => self.recovery[index].map(|old| bandaged_deadline(at, old)),
                Severity::Serious => Some(serious_deadline(at)),
            };
        }
    }

    /// Thick Blood and a blood pact dress bleeding wounds together.
    pub(crate) fn dress_body_wounds(&mut self, at: u64) {
        self.start_recovery();
        let wounds = &mut self.actors[crate::ActorId::PLAYER.0 as usize].health.wounds;
        for (w, due) in wounds.iter_mut().zip(&mut self.recovery) {
            if w.location == Location::Body && w.severity == Severity::Serious && !w.treated {
                w.treated = true;
                *due = Some(serious_deadline(at));
            }
        }
    }

    /// The first whole turn on which this light wound will have healed.
    pub fn light_wound_due(&self, index: usize) -> Option<u64> {
        if self.player().health.wounds.get(index)?.severity != Severity::Light {
            return None;
        }
        self.recovery.get(index)?.map(|ticks| ticks.div_ceil(TURN))
    }

    /// Time of the next change of a given severity on the character sheet.
    pub fn next_recovery(&self, severity: Severity) -> Option<u64> {
        self.player()
            .health
            .wounds
            .iter()
            .zip(&self.recovery)
            .filter(|(w, _)| w.severity == severity)
            .filter_map(|(_, &due)| due)
            .min()
            .map(|ticks| ticks.div_ceil(TURN))
    }

    /// All changes to the wound list also move the corresponding dates.
    /// A strained back is recorded here just like a cut, without spilling blood.
    pub(crate) fn record_wound(&mut self, wound: Wound) {
        self.recovery.truncate(self.player().health.wounds.len());
        self.player_mut().health.wounds.push(wound);
        self.start_recovery();
    }

    pub(crate) fn change_wound_severity(&mut self, index: usize, severity: Severity) {
        let wound = &mut self.player_mut().health.wounds[index];
        if wound.severity != severity {
            wound.severity = severity;
            if let Some(due) = self.recovery.get_mut(index) {
                *due = None;
            }
        }
        self.start_recovery();
    }

    pub(crate) fn remove_wound(&mut self, index: usize) -> Wound {
        self.start_recovery();
        self.recovery.remove(index);
        self.player_mut().health.wounds.remove(index)
    }

    pub(crate) fn recover_wounds(&mut self, events: &mut Vec<Event>) {
        self.start_recovery();
        // A long journey can cross both deadlines. Begin the second
        // stage at the original deadline, not at the end of the journey.
        while let Some((at, index)) = self
            .recovery
            .iter()
            .enumerate()
            .filter_map(|(i, &due)| Some((due.filter(|&t| t <= self.time)?, i)))
            .min()
        {
            let wound = self.player().health.wounds[index];
            let line = match wound.severity {
                Severity::Serious => {
                    self.player_mut().health.wounds[index].severity = Severity::Light;
                    self.recovery[index] =
                        Some(at.saturating_add(HEALING_TICKS.div_ceil(RULES.bandage_speed)));
                    &RECOVERY.improved
                }
                Severity::Light => {
                    self.remove_wound(index);
                    &RECOVERY.healed
                }
            };
            events.push(Event::Message(
                line.replace("{place}", wound.location.name()),
            ));
        }
    }
}

/// What a blow does, by its damage after armour against the target's
/// wound threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Hurt {
    /// Stopped by armour.
    None,
    /// Up to half the threshold: that much stamina lost.
    Graze(i32),
    Light,
    Serious,
    /// Double the threshold or more.
    Mortal,
}

pub fn classify(damage: i32, threshold: i32) -> Hurt {
    if damage <= 0 {
        Hurt::None
    } else if damage >= 2 * threshold {
        Hurt::Mortal
    } else if damage > threshold {
        Hurt::Serious
    } else if damage * 2 > threshold {
        Hurt::Light
    } else {
        Hurt::Graze(damage)
    }
}

/// Wound points at which a looter is down and dying.
pub const DOWN_AT: u32 = 6;
/// Wound points of a looter pulled back from dying.
pub const STABILISED_AT: u32 = 5;
/// Turns of dying per point of Brawn.
pub const DYING_TURNS_PER_BRAWN: u32 = 5;
/// A bleeding body wound costs one stamina every this many turns.
pub const BLEED_STAMINA_TURNS: u32 = 5;
/// With no stamina left, bleeding costs a wound point every this many turns.
pub const BLEED_WOUND_TURNS: u32 = 30;

/// The injuries of a looter.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Health {
    pub wounds: Vec<Wound>,
    /// Turns left to live, when dying.
    pub dying: Option<u32>,
    /// Saved from dying: alive, at five wound points, and in no state to
    /// fight until healed.
    pub stabilised: bool,
    /// Turns counted toward the next loss from bleeding.
    pub bleed_clock: u32,
    /// Carrying a sickness from a bite: the stamina pool shrinks each dawn.
    pub diseased: bool,
    /// Stamina pool lost to disease so far.
    pub pool_lost: i32,
    /// Mortal wounds survived: each takes one off the wound threshold.
    pub scars: u8,
    /// Last night's drink is still felt.
    pub sore_head: bool,
    /// Venom in the blood.
    pub poison: Option<crate::roster::Poison>,
    /// Turns left of each numbing touch; each takes 2 off Agility.
    pub numb: Vec<u32>,
    /// Agility as it was before it was numbed.
    pub agility_was: Option<u8>,
    /// Turns left unable to move.
    pub paralysed: u32,
    /// Grave mold in the lungs: a smaller stamina pool and a cough.
    pub spore_lung: bool,
    /// Stamina pool a wight has drained, until a night at camp.
    pub drained: i32,
    /// Endurance a wraith's chill has taken, until a night at camp. Each
    /// point is two off the stamina pool and one off the wound threshold.
    pub chilled: u8,
    /// A dawn came without food: the stamina pool is halved until the
    /// looter eats.
    pub hungry: bool,
    /// Stamina given away for good. It is not saved here: the camp knows
    /// who gave it (`odrun.rs`).
    #[serde(skip)]
    pub breath_given: i32,
}

impl Health {
    pub fn wound_points(&self) -> u32 {
        let from_wounds: u32 = self.wounds.iter().map(|w| w.severity.points()).sum();
        if self.stabilised {
            from_wounds.max(STABILISED_AT)
        } else {
            from_wounds
        }
    }

    /// Penalty to every check from all wounds together, and from a
    /// sore head.
    pub fn penalty(&self) -> i32 {
        self.wounds.iter().map(|w| w.penalty()).sum::<i32>() + self.sore_head as i32
    }

    /// What the log calls that penalty.
    pub fn penalty_label(&self) -> &'static str {
        match (self.wounds.iter().any(|w| w.penalty() > 0), self.sore_head) {
            (true, true) => "wounds and a sore head",
            (false, true) => "a sore head",
            _ => "wounds",
        }
    }

    pub fn is_down(&self) -> bool {
        self.dying.is_some()
    }

    pub(crate) fn has_untreated_serious(&self, location: Location) -> bool {
        self.wounds
            .iter()
            .any(|w| w.location == location && w.severity == Severity::Serious && !w.treated)
    }

    /// An untreated serious body wound bleeds.
    pub fn is_bleeding(&self) -> bool {
        self.has_untreated_serious(Location::Body)
    }

    /// Movement cost in percent: double with an untreated serious leg
    /// wound, one and a half times with a treated one, triple when dying.
    pub fn move_cost_percent(&self) -> u32 {
        if self.is_down() {
            300
        } else if self.has_untreated_serious(Location::Legs) {
            200
        } else if self
            .wounds
            .iter()
            .any(|w| w.location == Location::Legs && w.severity == Severity::Serious)
        {
            150
        } else {
            100
        }
    }

    /// The wound most in need of care: an untreated serious one first,
    /// then an untreated light one.
    pub fn worst_untreated(&self) -> Option<usize> {
        self.wounds
            .iter()
            .enumerate()
            .filter(|(_, w)| !w.treated)
            .max_by_key(|(_, w)| w.severity)
            .map(|(i, _)| i)
    }

    /// A one-line summary for the status strip, e.g. "light head, serious
    /// legs (bandaged)".
    pub fn summary(&self) -> String {
        if self.wounds.is_empty() && !self.stabilised {
            return "none".into();
        }
        // Past three the list no longer fits a status line.
        if self.wounds.len() > 3 {
            let serious = self
                .wounds
                .iter()
                .filter(|w| w.severity == Severity::Serious)
                .count();
            let untreated = self.wounds.iter().filter(|w| !w.treated).count();
            return format!(
                "{} wounds, {serious} serious, {untreated} untreated",
                self.wounds.len()
            );
        }
        let mut parts: Vec<String> = self
            .wounds
            .iter()
            .map(|w| {
                format!(
                    "{} {}{}",
                    w.severity.name(),
                    w.location.name(),
                    if w.treated { " (treated)" } else { "" }
                )
            })
            .collect();
        if self.stabilised {
            parts.push("pulled back from death".into());
        }
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Background};

    fn camp() -> World {
        let b = Background::Thief;
        let mut world = World::new_practice(7, "Ansa", b.character(), Some(b));
        world.start_at_camp(b.silver());
        world
    }

    #[test]
    fn a_day_for_each_light_wound_from_its_own_tick_even_across_dawn() {
        let mut w = camp();
        let day = DAY_TURNS + NIGHT_TURNS;
        w.skip(day - 1, &mut vec![]);
        w.pass_time(1, &mut vec![]);
        w.add_wound(Location::Head, Severity::Light, &mut vec![]);
        let first = w.time() + HEALING_TICKS;
        assert_eq!(w.light_wound_due(0), Some(2 * day));
        w.skip(1, &mut vec![]);
        assert_eq!(w.player().health.wound_points(), 1);
        w.add_wound(Location::Legs, Severity::Serious, &mut vec![]);
        w.task_setback(None, &mut vec![]);
        assert_eq!(w.recovery, [Some(first), None, Some(first + TURN)]);
        assert_eq!(w.light_wound_due(1), None);
        assert_eq!(w.light_wound_due(3), None);

        w.skip(day - 2, &mut vec![]);
        w.pass_time((TURN - 1) as u32, &mut vec![]);
        assert_eq!(w.time(), first - 1);
        assert_eq!(w.player().health.wound_points(), 4);
        let mut events = Vec::new();
        w.pass_time(1, &mut events);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(s) if s.contains("head has healed"))));
        assert_eq!(w.player().health.penalty(), 3);
        assert_eq!(w.recovery, [None, Some(first + TURN)]);
        let events = w.perform(Action::Wait);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(s) if s.contains("body has healed"))));
        assert_eq!(w.player().health.wound_points(), 2);
        assert_eq!(w.recovery, [None]);
        w.skip(day, &mut vec![]);
        assert_eq!(w.player().health.wounds[0].severity, Severity::Serious);
    }

    #[test]
    fn bandages_halve_the_remaining_time_and_a_fumble_cancels_it() {
        for die in [6, 1] {
            let mut w = camp();
            w.add_wound(Location::Head, Severity::Light, &mut vec![]);
            let due = w.time() + HEALING_TICKS;
            w.skip(10, &mut vec![]);
            let dressed = w.time();
            let seed = (0..1000)
                .find(|&seed| {
                    let mut rng = crate::rng::Rng::new(seed);
                    (rng.range(1, 6), rng.range(1, 6)) == (die, die)
                })
                .unwrap();
            w.play_rng = crate::rng::Rng::new(seed);
            w.perform(Action::Treat);
            if die == 6 {
                assert!(w.player().health.wounds[0].treated);
                assert_eq!(w.recovery, [Some(dressed + (due - dressed) / 2)]);
            } else {
                assert_eq!(w.player().health.wounds[0].severity, Severity::Serious);
                assert_eq!(w.recovery, [None]);
            }
            w.skip(DAY_TURNS + NIGHT_TURNS, &mut vec![]);
            assert_eq!(
                w.player().health.wound_points(),
                if die == 6 { 0 } else { 2 }
            );
        }
    }

    #[test]
    fn a_dressing_preserves_elapsed_time_even_between_turns() {
        let mut w = camp();
        w.add_wound(Location::Body, Severity::Light, &mut vec![]);
        let old = w.recovery[0].unwrap();
        w.skip((DAY_TURNS + NIGHT_TURNS) / 2, &mut vec![]);
        w.pass_time(1, &mut vec![]);
        w.treat_wound(0);
        let due = w.time() + (old - w.time()).div_ceil(2);
        w.treat_wound(0);
        assert_eq!(w.recovery, [Some(due)]);
        assert_eq!(w.player().health.penalty(), 0);
        w.pass_time((due - w.time() - 1) as u32, &mut vec![]);
        assert_eq!(w.player().health.wound_points(), 1);
        w.pass_time(1, &mut vec![]);
        assert!(w.recovery.is_empty());
    }

    #[test]
    fn three_days_from_treatment_restore_the_leg_and_half_a_day_closes_it() {
        let mut w = camp();
        let day = DAY_TURNS + NIGHT_TURNS;
        w.add_wound(Location::Legs, Severity::Serious, &mut vec![]);
        w.skip(4 * day, &mut vec![]);
        assert_eq!(w.next_recovery(Severity::Serious), None);
        assert_eq!(w.player().health.move_cost_percent(), 200);
        w.treat_wound(0);
        assert_eq!(w.next_recovery(Severity::Serious), Some(w.turn() + 3 * day));
        w.skip(3 * day - 1, &mut vec![]);
        assert_eq!(w.player().health.move_cost_percent(), 150);
        assert_eq!(w.player().health.penalty(), 1);
        w.skip(1, &mut vec![]);
        assert_eq!(w.player().health.summary(), "light legs (treated)");
        assert_eq!(w.player().health.move_cost_percent(), 100);
        assert_eq!(w.player().health.penalty(), 0);
        assert_eq!(w.light_wound_due(0), Some(w.turn() + day / 2));
        w.skip(day / 2, &mut vec![]);
        assert!(w.player().health.wounds.is_empty());
    }

    #[test]
    fn one_long_journey_can_pass_both_deadlines() {
        let mut w = camp();
        w.add_wound(Location::Body, Severity::Serious, &mut vec![]);
        w.treat_wound(0);
        let mut events = Vec::new();
        w.skip(4 * (DAY_TURNS + NIGHT_TURNS), &mut events);
        let changes: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(s) if s.contains("wound to your body") => Some(s),
                _ => None,
            })
            .collect();
        assert_eq!(changes.len(), 2);
        assert!(changes[0].contains("eased"));
        assert!(changes[1].contains("healed"));
        assert!(w.recovery.is_empty());
        assert!(w.player().health.wounds.is_empty());
    }

    #[test]
    fn damage_against_threshold_gives_the_wound() {
        // Threshold 7, as an untrained looter has.
        assert_eq!(classify(0, 7), Hurt::None);
        assert_eq!(classify(-2, 7), Hurt::None);
        assert_eq!(classify(3, 7), Hurt::Graze(3));
        assert_eq!(classify(4, 7), Hurt::Light);
        assert_eq!(classify(7, 7), Hurt::Light);
        assert_eq!(classify(8, 7), Hurt::Serious);
        assert_eq!(classify(13, 7), Hurt::Serious);
        assert_eq!(classify(14, 7), Hurt::Mortal);
        // Even threshold: exactly half is still a graze.
        assert_eq!(classify(5, 10), Hurt::Graze(5));
        assert_eq!(classify(6, 10), Hurt::Light);
    }

    #[test]
    fn locations_follow_the_d6() {
        let rolled: Vec<Location> = (1..=6).map(Location::from_d6).collect();
        use Location::*;
        assert_eq!(rolled, vec![Head, Body, Body, Body, Legs, Legs]);
    }

    #[test]
    fn wound_points_and_penalties_add_up() {
        let mut h = Health::default();
        assert_eq!(h.summary(), "none");
        let wound = |location, severity| Wound {
            location,
            severity,
            treated: false,
        };
        h.wounds.push(wound(Location::Head, Severity::Light));
        h.wounds.push(wound(Location::Legs, Severity::Serious));
        assert_eq!(h.wound_points(), 3);
        assert_eq!(h.penalty(), 3);
        assert_eq!(h.move_cost_percent(), 200);
        assert!(!h.is_bleeding());
        assert_eq!(h.worst_untreated(), Some(1));
        h.wounds[1].treated = true;
        assert_eq!(h.penalty(), 2);
        assert_eq!(h.move_cost_percent(), 150);
        assert_eq!(h.worst_untreated(), Some(0));
        h.wounds[0].treated = true;
        assert_eq!(h.penalty(), 1);
        assert_eq!(h.wound_points(), 3, "treatment leaves the wound points");
        assert_eq!(h.worst_untreated(), None);
        h.wounds.push(wound(Location::Body, Severity::Serious));
        assert!(h.is_bleeding());
        assert_eq!(
            h.summary(),
            "light head (treated), serious legs (treated), serious body"
        );
    }
}
