//! Wounds. A looter has no hit points: a stamina pool soaks up grazes and
//! effort, and six wound points fill with real injuries.

/// Where a blow lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Location {
    Head,
    Body,
    Legs,
}

impl Location {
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
/// Turns a light wound takes off what a dying looter has left.
pub const DYING_LIGHT: u32 = 2;
/// Turns a serious wound takes off it. A mortal one ends it.
pub const DYING_SERIOUS: u32 = 5;
/// A bleeding body wound costs one stamina every this many turns.
pub const BLEED_STAMINA_TURNS: u32 = 5;
/// With no stamina left, bleeding costs a wound point every this many turns.
pub const BLEED_WOUND_TURNS: u32 = 20;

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

    fn has_untreated_serious(&self, location: Location) -> bool {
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
