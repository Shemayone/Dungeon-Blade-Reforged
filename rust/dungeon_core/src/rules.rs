//! The tabletop-style character rules: six attributes, eighteen skills
//! (three per attribute) and what it costs to raise them.
//!
//! Taken from the "RPG SYSTEM - DUNGEON BLADE" design sheet. The system is
//! classless: any character may buy any skill.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Attribute {
    Strength,
    Agility,
    Endurance,
    Wisdom,
    Wits,
    Willpower,
}

impl Attribute {
    pub const ALL: [Attribute; 6] = [
        Self::Strength,
        Self::Agility,
        Self::Endurance,
        Self::Wisdom,
        Self::Wits,
        Self::Willpower,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Strength => "Strength",
            Self::Agility => "Agility",
            Self::Endurance => "Endurance",
            Self::Wisdom => "Wisdom",
            Self::Wits => "Wits",
            Self::Willpower => "Willpower",
        }
    }

    pub fn skills(self) -> [Skill; 3] {
        let i = self as usize * 3;
        [Skill::ALL[i], Skill::ALL[i + 1], Skill::ALL[i + 2]]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Skill {
    // Strength
    Might,
    Melee,
    Toil,
    // Agility
    Stealth,
    Marksmanship,
    Dodge,
    // Endurance
    Packing,
    Brawn,
    Stamina,
    // Wisdom
    Lore,
    Crafting,
    Witchcraft,
    // Wits
    Detection,
    Healing,
    Poisons,
    // Willpower
    Bargain,
    Guts,
    Empathy,
}

impl Skill {
    /// In attribute order, three per attribute.
    pub const ALL: [Skill; 18] = [
        Self::Might,
        Self::Melee,
        Self::Toil,
        Self::Stealth,
        Self::Marksmanship,
        Self::Dodge,
        Self::Packing,
        Self::Brawn,
        Self::Stamina,
        Self::Lore,
        Self::Crafting,
        Self::Witchcraft,
        Self::Detection,
        Self::Healing,
        Self::Poisons,
        Self::Bargain,
        Self::Guts,
        Self::Empathy,
    ];

    pub fn attribute(self) -> Attribute {
        Attribute::ALL[self as usize / 3]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Might => "Might",
            Self::Melee => "Melee",
            Self::Toil => "Toil",
            Self::Stealth => "Stealth",
            Self::Marksmanship => "Marksmanship",
            Self::Dodge => "Dodge",
            Self::Packing => "Packing",
            Self::Brawn => "Brawn",
            Self::Stamina => "Stamina",
            Self::Lore => "Lore",
            Self::Crafting => "Crafting",
            Self::Witchcraft => "Witchcraft",
            Self::Detection => "Detection",
            Self::Healing => "Healing",
            Self::Poisons => "Poisons",
            Self::Bargain => "Bargain",
            Self::Guts => "Guts",
            Self::Empathy => "Empathy",
        }
    }

    /// What the skill is for.
    pub fn purpose(self) -> &'static str {
        match self {
            Self::Might => "Bashing doors and hand-to-hand combat.",
            Self::Melee => "Fighting with melee weapons.",
            Self::Toil => "Manual labour with tools: breaking sealed stone doors, digging entrances. Makes arduous tasks easier.",
            Self::Stealth => "Makes less noise around monsters and helps against untriggered traps.",
            Self::Marksmanship => "Fighting with ranged weapons.",
            Self::Dodge => "Natural defense in a fight, and helps against triggered traps.",
            Self::Packing => "Carry more: reduces the weight of bulky items.",
            Self::Brawn => "Defense against wounds and poisons.",
            Self::Stamina => "Endure long fights and long toil: arduous tasks cost less stamina.",
            Self::Lore => "Read scrolls, identify items, read dangers.",
            Self::Crafting => "Craft tools, traps and devices that warn of someone's presence.",
            Self::Witchcraft => "Sorcery, and concocting potions and bombs.",
            Self::Detection => "Detect untriggered traps, sense dangers, find hidden things.",
            Self::Healing => "Acute healing and wound management.",
            Self::Poisons => "Craft poisons and treat poisoning.",
            Self::Bargain => "Negotiating the price of loot.",
            Self::Guts => "Defense against horror, and tolerance of wounds and pain.",
            Self::Empathy => "Dialogue.",
        }
    }

    /// Skills that get a minor bonus from this one.
    pub fn supports(self) -> &'static [Skill] {
        match self {
            Self::Packing => &[Self::Bargain],
            Self::Poisons => &[Self::Healing, Self::Witchcraft],
            _ => &[],
        }
    }
}

pub const MIN_RATING: u8 = 1;
pub const MAX_RATING: u8 = 6;
/// Attributes begin at 2; lowering one to 1 gives points back.
pub const ATTRIBUTE_START: u8 = 2;
/// Skills begin at 1.
pub const SKILL_START: u8 = 1;

/// Points a new looter has to spend.
pub const CREATION_POINTS: i32 = 40;
/// Stones anyone carries without penalty, before Strength and Packing.
/// A full first haul weighs about 18 stones and a fighter's kit with a
/// pickaxe about 21: at 10 there was room for a stone or two of loot,
/// and at 16 for most of what the pack holds.
pub const CARRY_BASE: i32 = 16;
/// No rating may start above this.
pub const CREATION_MAX_RATING: u8 = 5;

/// Name of a skill rating, where the sheet gives one.
pub fn skill_rating_name(rating: u8) -> &'static str {
    match rating {
        1 => "starting",
        2 => "below average",
        3 => "average",
        4 => "above average",
        5 => "skilled",
        _ => "exceptional",
    }
}

/// Cost of the step up to `rating` from the one below it.
fn skill_step_cost(rating: u8) -> i32 {
    // 2: 2, 3: 4, 4: 6, 5: 8, 6: 10
    (rating as i32 - 1) * 2
}

/// Cost of the step up to `rating` from the one below it.
fn attribute_step_cost(rating: u8) -> i32 {
    match rating {
        2 => 2, // i.e. dropping from 2 to 1 refunds 2
        3 => 2,
        4 => 4,
        5 => 8,
        6 => 10,
        _ => 0,
    }
}

/// Total points a skill at `rating` has cost. Costs are cumulative.
pub fn skill_total_cost(rating: u8) -> i32 {
    (SKILL_START + 1..=rating).map(skill_step_cost).sum()
}

/// Total points an attribute at `rating` has cost; negative below the
/// starting value.
pub fn attribute_total_cost(rating: u8) -> i32 {
    if rating < ATTRIBUTE_START {
        -(rating + 1..=ATTRIBUTE_START)
            .map(attribute_step_cost)
            .sum::<i32>()
    } else {
        (ATTRIBUTE_START + 1..=rating)
            .map(attribute_step_cost)
            .sum()
    }
}

/// A character's ratings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Character {
    attributes: [u8; 6],
    skills: [u8; 18],
    /// What dread has done: 0 steady, 1 shaken, 2 haunted. Kept here so
    /// that every check sees it.
    #[serde(default)]
    fear: u8,
    /// Marked past bearing the sun, and standing in it: every check
    /// sees it.
    #[serde(default)]
    sun_shy: bool,
    /// A flask of spirits is still at work.
    tipsy: bool,
    /// Dawns gone without water, as many as count: a point off every
    /// check for each.
    thirst: u8,
    /// Derived from the looter's saved mood when it changes or is loaded.
    #[serde(skip)]
    mood_check: i8,
    /// The sword bound to the looter has gone two days without blood.
    /// Derived, as the mood is.
    #[serde(skip)]
    blade_hunger: bool,
    /// The cold has got into the looter's hands. Derived.
    #[serde(skip)]
    cold: bool,
    /// The reckoner's tally, while the looter is doing something.
    #[serde(skip)]
    pub(crate) tally: crate::artifacts::Tally,
}

impl Default for Character {
    fn default() -> Self {
        Self {
            attributes: [ATTRIBUTE_START; 6],
            skills: [SKILL_START; 18],
            fear: 0,
            sun_shy: false,
            tipsy: false,
            thirst: 0,
            mood_check: 0,
            blade_hunger: false,
            cold: false,
            tally: Default::default(),
        }
    }
}

impl Character {
    pub fn attribute(&self, a: Attribute) -> u8 {
        self.attributes[a as usize]
    }

    /// Sets an attribute outright: for what numbs or drains for a time.
    pub(crate) fn force_attribute(&mut self, a: Attribute, value: u8) {
        self.attributes[a as usize] = value;
    }

    /// 0 steady, 1 shaken, 2 haunted.
    pub fn fear(&self) -> u8 {
        self.fear
    }

    pub fn sun_shy(&self) -> bool {
        self.sun_shy
    }

    pub(crate) fn set_sun_shy(&mut self, shy: bool) {
        self.sun_shy = shy;
    }

    pub fn tipsy(&self) -> bool {
        self.tipsy
    }

    pub(crate) fn set_tipsy(&mut self, tipsy: bool) {
        self.tipsy = tipsy;
    }

    pub fn thirst(&self) -> u8 {
        self.thirst
    }

    pub(crate) fn set_thirst(&mut self, thirst: u8) {
        self.thirst = thirst;
    }

    /// The signed effect of mood on a skill check.
    pub fn mood_check(&self) -> i8 {
        self.mood_check
    }

    pub fn blade_hunger(&self) -> bool {
        self.blade_hunger
    }

    pub(crate) fn set_blade_hunger(&mut self, starved: bool) {
        self.blade_hunger = starved;
    }

    pub fn cold(&self) -> bool {
        self.cold
    }

    pub(crate) fn set_cold(&mut self, cold: bool) {
        self.cold = cold;
    }

    pub(crate) fn set_mood_check(&mut self, modifier: i8) {
        self.mood_check = modifier;
    }

    pub(crate) fn set_fear(&mut self, fear: u8) {
        self.fear = fear;
    }

    pub fn skill(&self, s: Skill) -> u8 {
        self.skills[s as usize]
    }

    /// Stamina pool: spent on blows, dodges, digging and running.
    pub fn stamina_pool(&self) -> i32 {
        6 + 2 * self.attribute(Attribute::Endurance) as i32 + 2 * self.skill(Skill::Stamina) as i32
    }

    /// Weight in stones carried without penalty: the base, and four
    /// for each point of Strength and of Packing.
    pub fn carry_limit(&self) -> i32 {
        CARRY_BASE
            + 4 * self.attribute(Attribute::Strength) as i32
            + 4 * self.skill(Skill::Packing) as i32
    }

    /// Damage in one blow above this is a serious wound.
    pub fn wound_threshold(&self) -> i32 {
        4 + self.attribute(Attribute::Endurance) as i32 + self.skill(Skill::Brawn) as i32
    }

    /// Who acts first when a fight starts.
    pub fn initiative(&self) -> i32 {
        self.attribute(Attribute::Agility) as i32 + self.attribute(Attribute::Wits) as i32
    }

    /// Dread held before panicking.
    pub fn nerve(&self) -> i32 {
        6 + 2 * self.attribute(Attribute::Willpower) as i32 + 2 * self.skill(Skill::Guts) as i32
    }

    /// Points it would take to raise an attribute one step, or `None` at
    /// the top.
    pub fn attribute_raise_cost(&self, a: Attribute) -> Option<i32> {
        let r = self.attribute(a);
        (r < MAX_RATING).then(|| attribute_total_cost(r + 1) - attribute_total_cost(r))
    }

    /// Points it would take to raise a skill one step, or `None` at the top.
    pub fn skill_raise_cost(&self, s: Skill) -> Option<i32> {
        let r = self.skill(s);
        (r < MAX_RATING).then(|| skill_total_cost(r + 1) - skill_total_cost(r))
    }

    /// Raises a skill one step, if it is not at the top.
    pub fn raise_skill(&mut self, s: Skill) {
        if self.skill(s) < MAX_RATING {
            self.skills[s as usize] += 1;
        }
    }

    /// Raises an attribute one step, if it is not at the top.
    pub fn raise_attribute(&mut self, a: Attribute) {
        if self.attribute(a) < MAX_RATING {
            self.attributes[a as usize] += 1;
        }
    }

    /// Creation points spent so far.
    pub fn points_spent(&self) -> i32 {
        self.attributes
            .iter()
            .map(|r| attribute_total_cost(*r))
            .sum::<i32>()
            + self
                .skills
                .iter()
                .map(|r| skill_total_cost(*r))
                .sum::<i32>()
    }

    /// Sets an attribute if the rating is legal and the total stays within
    /// `budget`. Returns whether it changed.
    pub fn set_attribute(&mut self, a: Attribute, rating: u8, budget: i32) -> bool {
        self.try_change(budget, |c| c.attributes[a as usize] = rating, rating)
    }

    /// Sets a skill if the rating is legal and the total stays within
    /// `budget`. Returns whether it changed.
    pub fn set_skill(&mut self, s: Skill, rating: u8, budget: i32) -> bool {
        self.try_change(budget, |c| c.skills[s as usize] = rating, rating)
    }

    fn try_change(&mut self, budget: i32, change: impl FnOnce(&mut Self), rating: u8) -> bool {
        if !(MIN_RATING..=MAX_RATING).contains(&rating) {
            return false;
        }
        let mut next = self.clone();
        change(&mut next);
        if next.points_spent() > budget {
            return false;
        }
        *self = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_skills_per_attribute() {
        for a in Attribute::ALL {
            for s in a.skills() {
                assert_eq!(s.attribute(), a);
            }
        }
        assert_eq!(Skill::Toil.attribute(), Attribute::Strength);
        assert_eq!(Skill::Bargain.attribute(), Attribute::Willpower);
    }

    #[test]
    fn costs_match_the_sheet_and_accumulate() {
        // Skills: 0, 2, 4, 6, 8, 10 per step.
        assert_eq!(
            (1..=6).map(skill_total_cost).collect::<Vec<_>>(),
            vec![0, 2, 6, 12, 20, 30]
        );
        // Attributes: -2, start, 2, 4, 8, 10 per step.
        assert_eq!(
            (1..=6).map(attribute_total_cost).collect::<Vec<_>>(),
            vec![-2, 0, 2, 6, 14, 24]
        );
    }

    #[test]
    fn derived_values_follow_the_formulas() {
        let mut c = Character::default();
        assert_eq!(c.stamina_pool(), 6 + 4 + 2);
        assert_eq!(c.carry_limit(), CARRY_BASE + 8 + 4);
        assert_eq!(c.wound_threshold(), 4 + 2 + 1);
        assert_eq!(c.initiative(), 4);
        assert_eq!(c.nerve(), 6 + 4 + 2);
        assert!(c.set_attribute(Attribute::Endurance, 4, 40));
        assert!(c.set_skill(Skill::Stamina, 3, 40));
        assert!(c.set_skill(Skill::Brawn, 3, 40));
        assert_eq!(c.stamina_pool(), 6 + 8 + 6);
        assert_eq!(c.wound_threshold(), 4 + 4 + 3);
        assert_eq!(c.skill_raise_cost(Skill::Stamina), Some(6));
        assert_eq!(c.attribute_raise_cost(Attribute::Endurance), Some(8));
    }

    #[test]
    fn budget_is_enforced_and_dump_stats_refund() {
        let mut c = Character::default();
        assert_eq!(c.points_spent(), 0);
        assert!(!c.set_skill(Skill::Melee, 3, 5), "costs 6");
        assert!(c.set_attribute(Attribute::Wisdom, 1, 5));
        assert_eq!(c.points_spent(), -2);
        assert!(c.set_skill(Skill::Melee, 3, 5), "6 - 2 = 4 fits");
        assert!(!c.set_skill(Skill::Melee, 7, 100));
        assert_eq!(c.skill(Skill::Melee), 3);
    }
}
