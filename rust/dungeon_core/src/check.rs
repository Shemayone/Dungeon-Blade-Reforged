//! Checks: 2d6 plus attribute plus skill plus modifiers against a target
//! number, called out in full the way a referee would at a table.

use crate::rng::Rng;
use crate::rules::{Attribute, Character, Skill};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Difficulty {
    Easy,
    Standard,
    Hard,
    Severe,
    Heroic,
}

impl Difficulty {
    pub const ALL: [Difficulty; 5] = [
        Self::Easy,
        Self::Standard,
        Self::Hard,
        Self::Severe,
        Self::Heroic,
    ];

    pub fn target(self) -> i32 {
        match self {
            Self::Easy => 8,
            Self::Standard => 10,
            Self::Hard => 12,
            Self::Severe => 14,
            Self::Heroic => 17,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Standard => "Standard",
            Self::Hard => "Hard",
            Self::Severe => "Severe",
            Self::Heroic => "Heroic",
        }
    }
}

/// Something that helps or hinders a check, with the name the log gives it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Modifier {
    pub label: String,
    pub value: i32,
}

impl Modifier {
    pub fn new(label: impl Into<String>, value: i32) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

/// A supporting skill counts from this rating up.
pub const SUPPORT_RATING: u8 = 4;
/// Points above the target that make one degree of success.
pub const DEGREE_STEP: i32 = 3;

/// A rolled check with everything that went into it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CheckResult {
    #[serde(skip)]
    pub school: Option<crate::spells::School>,
    pub skill: Skill,
    pub attribute: Attribute,
    pub attribute_rating: u8,
    pub skill_rating: u8,
    pub dice: (u8, u8),
    pub modifiers: Vec<Modifier>,
    pub total: i32,
    /// The named difficulty, or `None` when the target comes from an
    /// opponent.
    pub difficulty: Option<Difficulty>,
    pub target: i32,
    pub success: bool,
    /// Double sixes: succeeds whatever the target.
    pub critical: bool,
    /// Double ones: fails whatever the total.
    pub fumble: bool,
    /// Degrees of success: one for each full three points above the
    /// target, and at least one on a critical. Zero on a failure.
    pub degrees: u32,
}

/// The modifiers a character brings to any check of a skill, including
/// conditions and +1 for each supporting skill rated 4 or more.
pub fn standing_modifiers(character: &Character, skill: Skill) -> Vec<Modifier> {
    let mut all: Vec<Modifier> = Skill::ALL
        .into_iter()
        .filter(|s| s.supports().contains(&skill) && character.skill(*s) >= SUPPORT_RATING)
        .map(|s| Modifier::new(s.name(), 1))
        .collect();
    match character.fear() {
        0 => {}
        1 if skill.attribute() == Attribute::Willpower => {
            all.push(Modifier::new("shaken by dread", -1))
        }
        1 => {}
        _ => all.push(Modifier::new("haunted by dread", -1)),
    }
    if character.sun_shy() {
        all.push(Modifier::new("the mark in daylight", -1));
    }
    if character.tipsy() && skill.attribute() == Attribute::Wits {
        all.push(Modifier::new("the drink", -1));
    }
    if character.thirst() > 0 {
        all.push(Modifier::new("thirst", -(character.thirst() as i32)));
    }
    if character.blade_hunger() {
        all.push(Modifier::new("the hungry sword", -1));
    }
    if character.cold() {
        all.push(Modifier::new(&crate::bushcraft::words().cold_modifier, -1));
    }
    if character.mood_check() != 0 {
        all.push(Modifier::new(
            &crate::provisions::mood_text().modifier,
            i32::from(character.mood_check()),
        ));
    }
    all
}

fn outcome(dice: (u8, u8), bonus: i32, target: i32) -> (bool, bool, bool, u32) {
    let critical = dice == (6, 6);
    let fumble = dice == (1, 1);
    let total = dice.0 as i32 + dice.1 as i32 + bonus;
    let success = !fumble && (critical || total >= target);
    let degrees = if success {
        (((total - target).max(0) / DEGREE_STEP) as u32).max(critical as u32)
    } else {
        0
    };
    (success, critical, fumble, degrees)
}

/// Rolls a check. `modifiers` are those of the circumstance; supporting
/// skills are added here.
pub fn check(
    rng: &mut Rng,
    character: &Character,
    skill: Skill,
    difficulty: Difficulty,
    modifiers: Vec<Modifier>,
) -> CheckResult {
    let mut roll = || (rng.range(1, 6) as u8, rng.range(1, 6) as u8);
    let first = resolve(character, skill, difficulty, modifiers, roll());
    character.recount(first, roll)
}

/// A check with the dice given, for tests and for replaying a roll.
pub fn resolve(
    character: &Character,
    skill: Skill,
    difficulty: Difficulty,
    mut modifiers: Vec<Modifier>,
    dice: (u8, u8),
) -> CheckResult {
    modifiers.extend(standing_modifiers(character, skill));
    resolve_against(
        character,
        skill,
        difficulty.target(),
        Some(difficulty),
        modifiers,
        dice,
    )
}

/// Rolls a check against a target an opponent sets, such as Might against
/// Might. Supporting skills are added here.
pub fn check_against(
    rng: &mut Rng,
    character: &Character,
    skill: Skill,
    target: i32,
    mut modifiers: Vec<Modifier>,
) -> CheckResult {
    let mut roll = || (rng.range(1, 6) as u8, rng.range(1, 6) as u8);
    modifiers.extend(standing_modifiers(character, skill));
    let first = resolve_against(character, skill, target, None, modifiers, roll());
    character.recount(first, roll)
}

/// A check against a plain target with the dice and the full list of
/// modifiers given. Nothing is added: this is what a pushed roll replays.
pub fn resolve_against(
    character: &Character,
    skill: Skill,
    target: i32,
    difficulty: Option<Difficulty>,
    modifiers: Vec<Modifier>,
    dice: (u8, u8),
) -> CheckResult {
    let attribute = skill.attribute();
    let attribute_rating = character.attribute(attribute);
    let skill_rating = character.skill(skill);
    let bonus = attribute_rating as i32
        + skill_rating as i32
        + modifiers.iter().map(|m| m.value).sum::<i32>();
    let (success, critical, fumble, degrees) = outcome(dice, bonus, target);
    CheckResult {
        school: None,
        skill,
        attribute,
        attribute_rating,
        skill_rating,
        dice,
        modifiers,
        total: dice.0 as i32 + dice.1 as i32 + bonus,
        difficulty,
        target,
        success,
        critical,
        fumble,
        degrees,
    }
}

/// Chance in percent that a check succeeds, counted over all 36 rolls.
pub fn chance(
    character: &Character,
    skill: Skill,
    difficulty: Difficulty,
    modifiers: &[Modifier],
) -> u32 {
    let bonus = character.attribute(skill.attribute()) as i32
        + character.skill(skill) as i32
        + modifiers.iter().map(|m| m.value).sum::<i32>()
        + standing_modifiers(character, skill)
            .iter()
            .map(|m| m.value)
            .sum::<i32>();
    let mut wins = 0;
    for a in 1..=6 {
        for b in 1..=6 {
            if outcome((a, b), bonus, difficulty.target()).0 {
                wins += 1;
            }
        }
    }
    (wins * 100 + 18) / 36
}

impl CheckResult {
    /// The line for the log, for example: `Might: 2d6 (4+3) + Strength 3 +
    /// Might 4 + bare hands -4 = 10 against Standard 10. Success.`
    pub fn describe(&self) -> String {
        let name = self.school.map_or_else(|| self.skill.name(), |s| s.name());
        let mut line = format!(
            "{}: 2d6 ({}+{}) + {} {} + {} {}",
            name,
            self.dice.0,
            self.dice.1,
            self.attribute.name(),
            self.attribute_rating,
            name,
            self.skill_rating,
        );
        for m in &self.modifiers {
            line += &format!(" + {} {:+}", m.label, m.value);
        }
        line += &match self.difficulty {
            Some(d) => format!(" = {} against {} {}. ", self.total, d.name(), self.target),
            None => format!(" = {} against {}. ", self.total, self.target),
        };
        line += match (self.critical, self.fumble, self.success) {
            (true, _, _) => "Double sixes: a critical success.",
            (_, true, _) => "Double ones: a fumble.",
            (_, _, true) => "Success.",
            _ => "Failure.",
        };
        if self.success && self.degrees > 0 && !self.critical {
            line += &format!(
                " {} degree{} to spare.",
                self.degrees,
                if self.degrees == 1 { "" } else { "s" }
            );
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::CREATION_POINTS;

    fn specialist() -> Character {
        // Strength 4, Might 4.
        let mut c = Character::default();
        assert!(c.set_attribute(Attribute::Strength, 4, CREATION_POINTS));
        assert!(c.set_skill(Skill::Might, 4, CREATION_POINTS));
        c
    }

    #[test]
    fn odds_match_the_design_table() {
        let untrained = Character::default();
        let odds = |c: &Character| -> Vec<u32> {
            Difficulty::ALL
                .iter()
                .map(|d| chance(c, Skill::Might, *d, &[]))
                .collect()
        };
        assert_eq!(odds(&untrained), vec![83, 58, 28, 8, 3]);
        assert_eq!(odds(&specialist()), vec![97, 97, 92, 72, 28]);
    }

    #[test]
    fn totals_degrees_and_the_log_line() {
        let c = specialist();
        let r = resolve(
            &c,
            Skill::Might,
            Difficulty::Standard,
            vec![Modifier::new("crowbar", 0)],
            (4, 3),
        );
        assert_eq!(r.total, 15);
        assert!(r.success && !r.critical && !r.fumble);
        assert_eq!(r.degrees, 1);
        assert_eq!(
            r.describe(),
            "Might: 2d6 (4+3) + Strength 4 + Might 4 + crowbar +0 = 15 against Standard 10. Success. 1 degree to spare."
        );
        let r = resolve(&c, Skill::Might, Difficulty::Heroic, vec![], (4, 3));
        assert!(!r.success);
        assert_eq!(r.degrees, 0);
        assert!(r.describe().ends_with("= 15 against Heroic 17. Failure."));
    }

    #[test]
    fn double_sixes_always_succeed_and_double_ones_always_fail() {
        let weak = Character::default();
        let r = resolve(&weak, Skill::Lore, Difficulty::Heroic, vec![], (6, 6));
        assert!(r.success && r.critical);
        assert_eq!(r.degrees, 1, "a critical has at least one degree");
        let r = resolve(
            &specialist(),
            Skill::Might,
            Difficulty::Easy,
            vec![],
            (1, 1),
        );
        assert!(!r.success && r.fumble);
        assert!(r.describe().ends_with("Double ones: a fumble."));
    }

    #[test]
    fn a_supporting_skill_at_four_adds_one() {
        let mut c = Character::default();
        assert_eq!(standing_modifiers(&c, Skill::Bargain), vec![]);
        assert!(c.set_skill(Skill::Packing, 4, CREATION_POINTS));
        assert_eq!(
            standing_modifiers(&c, Skill::Bargain),
            vec![Modifier::new("Packing", 1)]
        );
        assert!(c.set_skill(Skill::Poisons, 4, CREATION_POINTS));
        assert_eq!(standing_modifiers(&c, Skill::Healing).len(), 1);
        assert_eq!(standing_modifiers(&c, Skill::Witchcraft).len(), 1);
        assert_eq!(standing_modifiers(&c, Skill::Melee), vec![]);
        let r = resolve(&c, Skill::Bargain, Difficulty::Standard, vec![], (3, 3));
        assert_eq!(r.total, 6 + 2 + 1 + 1);
    }

    #[test]
    fn rolled_dice_are_fair() {
        let mut rng = Rng::new(7);
        let c = Character::default();
        let mut sum = 0u32;
        let n = 6000;
        for _ in 0..n {
            let r = check(&mut rng, &c, Skill::Guts, Difficulty::Standard, vec![]);
            assert!((1..=6).contains(&r.dice.0) && (1..=6).contains(&r.dice.1));
            sum += (r.dice.0 + r.dice.1) as u32;
        }
        let mean = sum as f64 / n as f64;
        assert!((mean - 7.0).abs() < 0.15, "mean of 2d6 was {mean}");
    }
}
