//! Blood spells use real wounds, armour and blood on the floor.
use crate::{
    actor::ActorId,
    combat::Family,
    geom::GridPos,
    rite::{RiteId, Target},
    spells::{Aim, Power, Spell},
    world::{Event, World},
    wound::{self, Hurt, Location, Severity},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct Rules {
    lance: i32,
    pierce: i32,
    bleed_chance: u32,
    bleed: u64,
    interval: u64,
    stamina: i32,
    iron: i32,
    agility: i32,
    iron_turns: u64,
    iron_critical: u64,
    borrowed_critical: u64,
    memory_dread: i32,
    boil: i32,
    boil_open: i32,
    boil_more: i32,
    boil_turns: u64,
    boil_penalty: i32,
    blast: [i32; 3],
    blast_pierce: i32,
    mirror: u64,
    mirror_reach: u32,
    mirror_critical: u64,
    red: u64,
    red_critical: u32,
}
static R: LazyLock<Rules> =
    LazyLock::new(|| ron::from_str(include_str!("../../../data/blood.ron")).expect("blood rules"));
static WORDS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/blood.ron")).expect("blood prose")
});
fn msg(k: &str) -> String {
    WORDS[k].clone()
}
fn say(e: &mut Vec<Event>, k: &str) {
    e.push(Event::Message(msg(k)))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Vein {
    id: ActorId,
    until: u64,
    next: u64,
    boiling: u64,
    boil_next: u64,
    at: GridPos,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blood {
    pub iron_until: u64,
    pub mirror: Option<(ActorId, u64)>,
    pub(crate) marked: bool,
    critical_until: u64,
    red_until: u64,
    heavy_until: u64,
    nimble: bool,
    veins: Vec<Vein>,
}
/// How near the other half of a blood mirror has to be.
pub(crate) fn mirror_reach() -> u32 {
    R.mirror_reach
}
impl Blood {
    /// The turn thickened blood runs freely again.
    pub(crate) fn heavy_until(&self) -> u64 {
        self.heavy_until
    }
    /// For the test scripts: every one of these spells at once.
    pub(crate) fn qa_all(&mut self, foe: ActorId, now: u64) {
        self.iron_until = now + 20;
        self.heavy_until = now + 20;
        self.mirror = Some((foe, now + 20));
    }
    pub(crate) fn leave_field(&mut self) {
        self.veins.clear();
        self.mirror = None;
    }
    pub(crate) fn restore_field(&mut self, old: &mut Self) {
        self.veins = std::mem::take(&mut old.veins);
    }
}
impl World {
    pub fn blood(&self) -> &Blood {
        &self.magic.blood
    }
    pub fn red_reach(&self) -> u32 {
        if self.scrying_reach() > 0 {
            return self.scrying_reach();
        }
        if self.blood().red_until > self.turn() {
            R.red_critical
        } else {
            crate::rite::rites().red_reach
        }
    }
    pub fn iron_armour(&self) -> i32 {
        if self.blood().iron_until > self.turn() {
            R.iron
        } else {
            0
        }
    }
    pub fn iron_penalty(&self) -> i32 {
        if self.iron_armour() > 0 && !self.blood().nimble {
            R.agility
        } else {
            0
        }
    }
    pub(crate) fn blood_stride(&self, cost: u32) -> u32 {
        if self.blood().heavy_until > self.turn() {
            cost * 2
        } else {
            cost
        }
    }
    pub fn blood_attack_penalty(&self, id: ActorId) -> i32 {
        if self
            .blood()
            .veins
            .iter()
            .any(|v| v.id == id && v.boiling > self.turn())
        {
            R.boil_penalty
        } else {
            0
        }
    }
    pub fn blood_defence_penalty(&self, id: ActorId) -> i32 {
        self.blood_attack_penalty(id)
    }
    pub fn bleeding(&self, id: ActorId) -> bool {
        self.blood()
            .veins
            .iter()
            .any(|v| v.id == id && v.until > self.turn())
    }
    fn living_body(&self, at: GridPos) -> Option<ActorId> {
        self.actor_at(at).filter(|id| {
            *id != ActorId::PLAYER
                && self.combat_stats(*id).is_some_and(|s| {
                    matches!(s.family, Family::Living | Family::Vermin) && !s.traits.spirit
                })
        })
    }
    fn mend_index(&self, option: u8) -> Option<usize> {
        self.player().health.wounds.iter().position(|w| {
            w.severity == Severity::Serious && (option == 0 || option == w.location as u8 + 1)
        })
    }
    pub(crate) fn blood_valid(&self, s: Spell, a: Aim) -> Result<(), String> {
        use Spell::*;
        match s {
            BloodLance if self.blood_area(s, a).is_empty() => Err(msg("path")),
            SiphonLife | BoilingBlood | BloodMirror if self.living_body(a.at).is_none() => {
                Err(msg("living"))
            }
            BloodMend
                if self.mend_index(a.option).is_none()
                    && (a.option != 0 || self.player().health.dying.is_none()) =>
            {
                Err(msg("wound"))
            }
            BorrowedStrength => self.later_target(RiteId::BorrowedStrength).map(|_| ()),
            BloodMemory if self.blood_memory(a.at).is_none() => Err(msg("memory")),
            CrimsonEruption if self.blood_bonus(a.at).is_none() => Err(msg("pool")),
            CrimsonEruption if a.option == 1 && a.at != self.player().pos => Err(msg("feet")),
            _ => Ok(()),
        }
    }
    pub fn blood_area(&self, s: Spell, a: Aim) -> Vec<GridPos> {
        let p = a.at;
        let from = self.player().pos;
        match s {
            Spell::BloodLance if from == p => vec![],
            Spell::BloodLance => {
                let mut path = vec![];
                for (x, y) in crate::path::line_between((from.x, from.y), (p.x, p.y))
                    .into_iter()
                    .chain([(p.x, p.y)])
                {
                    let q = GridPos::new(p.level, x, y);
                    if self.blocks_sight(q) || self.force_wall(q) {
                        break;
                    }
                    path.push(q);
                    if self.actor_at(q).is_some() {
                        break;
                    }
                }
                path
            }
            Spell::CrimsonEruption => {
                let mut out = vec![];
                let r = R.blast.len() as i32 - 1;
                for y in -r..=r {
                    for x in -r..=r {
                        let q = p.offset(x, y);
                        if self.levels[p.level].cell(q.x, q.y).is_some()
                            && !self.barrier_between(p, q)
                            && crate::path::line_clear((p.x, p.y), (q.x, q.y), |x, y| {
                                self.blocks_sight(GridPos::new(q.level, x, y))
                            })
                        {
                            out.push(q);
                        }
                    }
                }
                out
            }
            _ => vec![p],
        }
    }
    fn blood_damage(&mut self, id: ActorId, damage: i32, pierce: i32, e: &mut Vec<Event>) {
        if id == ActorId::PLAYER {
            let kind = self.player().kind;
            self.hurt_player_with(damage, Location::Body, kind, true, e);
            return;
        }
        let Some(stats) = self.combat_stats(id) else {
            return;
        };
        if stats.traits.spirit || stats.family == Family::Spirit {
            say(e, "empty");
            return;
        }
        let dealt = damage - (stats.armour - pierce).max(0);
        let hits = match wound::classify(dealt, stats.threshold) {
            Hurt::None => 0,
            Hurt::Light | Hurt::Graze(_) => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => stats.hits + self.actor(id).extra_hits + self.out_of_tier(id) as u32,
        };
        if self.is_visible(self.actor(id).pos) {
            e.push(Event::Message(
                msg("hit")
                    .replace("{who}", self.actor(id).kind.name())
                    .replace("{n}", &dealt.max(0).to_string()),
            ));
        }
        self.hurt_creature(id, hits, e);
    }
    fn open_vein(&mut self, id: ActorId, boil: bool, e: &mut Vec<Event>) {
        let now = self.turn();
        let at = self.actor(id).pos;
        if !self.actor(id).alive || self.living_body(at) != Some(id) {
            return;
        }
        let veins = &mut self.magic.blood.veins;
        let mut v = Vein {
            id,
            until: now + R.bleed,
            next: now + R.interval,
            boiling: 0,
            boil_next: 0,
            at,
        };
        if let Some(i) = veins.iter().position(|v| v.id == id) {
            v = veins.remove(i);
            v.until = now + R.bleed;
        }
        if boil {
            v.boiling = now + R.boil_turns;
            v.boil_next = now + 1;
        }
        veins.push(v);
        say(e, if boil { "boil" } else { "bleed" });
    }
    fn lance(&mut self, a: Aim, power: Power, e: &mut Vec<Event>) {
        let from = self.player().pos;
        let mut pierced = false;
        for (x, y) in crate::path::line_between((from.x, from.y), (a.at.x, a.at.y))
            .into_iter()
            .chain([(a.at.x, a.at.y)])
        {
            let at = GridPos::new(from.level, x, y);
            if self.blocks_sight(at) || self.force_wall(at) {
                break;
            }
            self.shatter_at(at, e);
            if let Some(id) = self.actor_at(at) {
                let damage = if pierced {
                    R.lance / 2
                } else if power == Power::Doubled {
                    R.lance * 2
                } else {
                    R.lance
                };
                self.blood_damage(id, damage, R.pierce, e);
                if self.living_body(at).is_some() && self.play_rng.percent(R.bleed_chance) {
                    self.open_vein(id, false, e);
                }
                if pierced || power != Power::Critical {
                    break;
                }
                pierced = true;
            }
        }
    }
    fn siphon(&mut self, id: ActorId, strong: bool, e: &mut Vec<Event>) {
        let hits = 1 + u32::from(self.bleeding(id));
        self.hurt_creature(id, hits, e);
        let killed = !self.actor(id).alive;
        let p = self.player_mut();
        let gain =
            (R.stamina * if strong { 2 } else { 1 }).min((p.stamina_max() - p.stamina).max(0));
        p.stamina += gain;
        if killed || strong {
            if let Some(i) = p
                .health
                .wounds
                .iter()
                .position(|w| w.severity == Severity::Light)
            {
                self.remove_wound(i);
            }
        }
        e.push(Event::Message(
            msg("siphon").replace("{n}", &gain.to_string()),
        ));
    }
    fn mend(&mut self, option: u8, power: Power, e: &mut Vec<Event>) {
        for _ in 0..if power == Power::Doubled { 2 } else { 1 } {
            if let Some(i) = self.mend_index(option) {
                if power == Power::Critical {
                    self.remove_wound(i);
                } else {
                    self.change_wound_severity(i, Severity::Light);
                    self.treat_wound(i);
                }
            }
        }
        let h = &mut self.player_mut().health;
        if h.dying.take().is_some() {
            h.stabilised = h.wound_points() >= wound::DOWN_AT;
        }
        say(e, "mend");
    }
    fn eruption(&mut self, a: Aim, bonus: i32, strong: bool, e: &mut Vec<Event>) {
        for p in self.blood_area(Spell::CrimsonEruption, a) {
            self.shatter_at(p, e);
            let Some(id) = self.actor_at(p) else { continue };
            if id == ActorId::PLAYER && a.option == 1 {
                continue;
            }
            let n = R.blast[p.distance(a.at) as usize] + bonus;
            self.blood_damage(id, if strong { n * 2 } else { n }, R.blast_pierce, e);
        }
        self.exhaust_blood(a.at, (R.blast.len() - 1) as u32);
    }
    pub(crate) fn blood_cast(&mut self, s: Spell, a: Aim, p: Power, pool: i32, e: &mut Vec<Event>) {
        use Spell::*;
        let strong = matches!(p, Power::Critical | Power::Doubled);
        let now = self.turn();
        let victim = self.living_body(a.at);
        if p == Power::Reversed {
            match s {
                SiphonLife => {
                    self.player_mut().stamina = (self.player().stamina - R.stamina).max(0);
                    if let Some(id) = victim {
                        let x = &mut self.actors[id.0 as usize];
                        x.hits_taken = x.hits_taken.saturating_sub(1);
                    }
                }
                Ironblood => {
                    self.magic.blood.heavy_until = now + R.iron_turns;
                    say(e, "slowed");
                }
                BorrowedStrength => self.owe_weakness(e),
                BloodMemory | RedSight => self.player_mut().dread += R.memory_dread,
                CrimsonEruption => self.eruption(Aim::new(self.player().pos), pool, false, e),
                _ => self.add_wound(Location::Body, Severity::Light, e),
            }
            return;
        }
        match s {
            BloodLance => self.lance(a, p, e),
            SiphonLife => {
                if let Some(id) = victim {
                    self.siphon(id, strong, e)
                }
            }
            Ironblood => {
                self.magic.blood.iron_until = now
                    + if strong {
                        R.iron_critical
                    } else {
                        R.iron_turns
                    };
                self.magic.blood.nimble = strong;
                say(e, "iron");
            }
            BloodMend => self.mend(a.option, p, e),
            BorrowedStrength => {
                self.later_works(
                    RiteId::BorrowedStrength,
                    Target::Nothing,
                    if p == Power::Doubled { 2 } else { 1 },
                    e,
                );
                if p == Power::Critical {
                    self.later.strong_until = now + R.borrowed_critical;
                }
            }
            BloodMemory => {
                if let Some(history) = self.read_blood(a.at, strong) {
                    e.push(Event::Message(history));
                }
            }
            BoilingBlood => {
                if let Some(id) = victim {
                    let base = if self.bleeding(id) {
                        R.boil_open
                    } else {
                        R.boil
                    };
                    self.blood_damage(id, if strong { 2 * base } else { base }, i32::MAX, e);
                    self.open_vein(id, true, e);
                }
            }
            CrimsonEruption => self.eruption(a, pool, strong, e),
            BloodMirror => {
                if let Some(id) = victim {
                    self.magic.blood.mirror = Some((id, now + R.mirror));
                    self.magic.blood.critical_until =
                        if strong { now + R.mirror_critical } else { 0 };
                    say(e, "mirror");
                }
            }
            RedSight => {
                self.sorcery.red_until = now + R.red;
                self.magic.blood.red_until = if strong { self.sorcery.red_until } else { 0 };
                say(e, "red");
            }
            _ => unreachable!(),
        }
    }
    fn mirror_target(&self) -> Option<ActorId> {
        let (id, until) = self.blood().mirror?;
        let here = self.player().pos;
        let a = self.actor(id);
        (until > self.turn()
            && a.alive
            && here.level == a.pos.level
            && here.distance(a.pos) <= R.mirror_reach)
            .then_some(id)
    }
    pub(crate) fn blood_share(&mut self, n: i32, e: &mut Vec<Event>) -> i32 {
        let Some(id) = self.mirror_target() else {
            return n;
        };
        let share = n * if self.blood().critical_until > self.turn() {
            3
        } else {
            2
        } / 4;
        if share <= 0 {
            return n;
        }
        e.push(Event::Message(
            msg("shared").replace("{n}", &share.to_string()),
        ));
        self.blood_damage(id, share, i32::MAX, e);
        n - share
    }
    pub(crate) fn blood_turn(&mut self, turns: u32, e: &mut Vec<Event>) {
        let now = self.turn();
        if self.magic.blood.iron_until != 0 && self.magic.blood.iron_until <= now {
            self.magic.blood.iron_until = 0;
            say(e, "soft");
        }
        if self.blood().mirror.is_some() && self.mirror_target().is_none() {
            self.magic.blood.mirror = None;
            say(e, "broken");
        }
        if turns == 0 || self.blood().veins.is_empty() {
            return;
        }
        for mut v in std::mem::take(&mut self.magic.blood.veins) {
            if !self.actor(v.id).alive {
                continue;
            }
            let pos = self.actor(v.id).pos;
            if v.at != pos {
                self.spill_wound(v.at, false, e);
                v.at = pos;
            }
            while v.boil_next > 0 && v.boil_next <= now.min(v.boiling) && self.actor(v.id).alive {
                self.blood_damage(v.id, R.boil_more, i32::MAX, e);
                v.boil_next += 1;
            }
            while v.next <= now.min(v.until) && self.actor(v.id).alive {
                self.hurt_creature(v.id, 1, e);
                v.next += R.interval;
            }
            if self.actor(v.id).alive && v.until > now {
                self.magic.blood.veins.push(v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{liquids::Liquid, rules::Attribute, spells::School, Action, ActorKind, Background};
    use Spell::*;
    fn world() -> World {
        let mut w = World::from_rows(
            &[
                "#########",
                "#.......#",
                "#.@.....#",
                "#.......#",
                "#########",
            ],
            Background::Sorcerer,
            2,
        );
        w.magic.arcane.orb_until = w.turn() + 500;
        w.refresh_sight();
        w
    }
    fn victim(w: &mut World, n: i32) -> ActorId {
        let id = w
            .spawn_actor(ActorKind::TombCultist, w.player().pos.offset(n, 0))
            .unwrap();
        w.actors[id.0 as usize].extra_hits = 15;
        id
    }
    fn work(w: &mut World, s: Spell, a: Aim, p: Power) {
        w.blood_valid(s, a).unwrap();
        w.blood_cast(s, a, p, 0, &mut vec![]);
    }
    #[test]
    fn blood_uses_will_and_real_wounds_only_living_bodies_feed_it() {
        let mut w = world();
        let at = w.player().pos.offset(1, 0);
        w.spawn_actor(ActorKind::BoneWalker, at).unwrap();
        for s in [SiphonLife, BoilingBlood, BloodMirror] {
            assert!(w.blood_valid(s, Aim::new(at)).is_err());
        }
        let events = w.perform(Action::Spell(BloodLance, Aim::new(at), None));
        assert!(events.iter().any(|e|matches!(e,Event::Check(c)if c.school==Some(School::Blood)&&c.attribute==Attribute::Willpower)));
        assert!(w.player().health.wound_points() >= 1);
        assert_eq!(w.liquid_at(w.player().pos), Some(Liquid::Blood));
    }
    #[test]
    fn boiling_and_siphon_use_the_same_bleeding_victim_and_expire() {
        let mut w = world();
        let id = victim(&mut w, 2);
        let at = Aim::new(w.actor(id).pos);
        work(&mut w, BoilingBlood, at, Power::Normal);
        assert!(w.bleeding(id));
        assert_eq!(w.blood_attack_penalty(id), 2);
        w.player_mut().stamina = 0;
        let hits = w.actor(id).hits_taken;
        work(&mut w, SiphonLife, at, Power::Normal);
        assert_eq!(w.actor(id).hits_taken, hits + 2);
        assert_eq!(w.player().stamina, 4);
        w.time += 600;
        w.blood_turn(6, &mut vec![]);
        assert!(!w.bleeding(id));
        assert_eq!(w.blood_defence_penalty(id), 0);
        assert!(w.actor(id).hits_taken > hits + 2);
    }
    #[test]
    fn blood_mirror_shares_only_the_remainder_and_breaks_with_distance_or_death() {
        let mut w = world();
        let id = victim(&mut w, 3);
        let at = Aim::new(w.actor(id).pos);
        work(&mut w, BloodMirror, at, Power::Critical);
        assert_eq!(w.blood_share(8, &mut vec![]), 2);
        assert!(w.actor(id).hits_taken > 0);
        w.time += 500;
        assert_eq!(w.blood_share(8, &mut vec![]), 4);
        w.actors[id.0 as usize].alive = false;
        assert_eq!(w.blood_share(8, &mut vec![]), 8);
        w.blood_turn(1, &mut vec![]);
        assert!(w.blood().mirror.is_none());
    }
    #[test]
    fn blood_mend_starts_a_dressed_light_recovery_for_each_wound() {
        let mut w = world();
        let aim = Aim::new(w.player().pos);
        w.add_wound(Location::Legs, Severity::Serious, &mut vec![]);
        w.add_wound(Location::Body, Severity::Serious, &mut vec![]);
        w.treat_wound(0);
        work(&mut w, BloodMend, aim, Power::Doubled);
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        for i in 0..2 {
            assert!(w.player().health.wounds[i].treated);
            assert_eq!(w.light_wound_due(i), Some(w.turn() + day / 2));
        }
    }

    #[test]
    fn iron_mending_and_borrowed_strength_keep_wound_and_debt_rules() {
        let mut w = world();
        let mut a = Aim::new(w.player().pos);
        w.add_wound(Location::Legs, Severity::Serious, &mut vec![]);
        w.add_wound(Location::Body, Severity::Serious, &mut vec![]);
        work(&mut w, Ironblood, a, Power::Normal);
        assert_eq!(w.iron_armour(), 3);
        assert_eq!(w.iron_penalty(), 1);
        a.option = 2;
        work(&mut w, BloodMend, a, Power::Critical);
        assert_eq!(w.player().health.wounds[0].location, Location::Legs);
        assert_eq!(w.player().health.wounds.len(), 1);
        assert_eq!(w.recovery, [None]);
        a.option = 0;
        // Above the attribute floor, observe both points of repayment.
        w.player_mut()
            .character
            .force_attribute(Attribute::Strength, 4);
        let seed = (0..1000)
            .find(|seed| {
                let mut rng = crate::rng::Rng::new(*seed);
                (rng.range(1, 6), rng.range(1, 6)) == (5, 6)
            })
            .unwrap();
        w.play_rng = crate::rng::Rng::new(seed);
        w.perform(Action::Spell(BorrowedStrength, a, None));
        assert!(w.blood_valid(BorrowedStrength, a).is_err());
        assert_eq!(w.strength_borrowed(), 2);
        w.time += 20100;
        w.later_turn(&mut vec![]);
        assert_eq!(w.strength_borrowed(), -2);
        w.later_slept(&mut vec![]);
        assert_eq!(w.strength_borrowed(), 0);
    }
    #[test]
    fn eruption_consumes_the_pool_and_new_spatter_cannot_chain() {
        let mut w = world();
        let id = victim(&mut w, 3);
        let at = w.actor(id).pos;
        let a = Aim::new(at);
        assert!(w.blood_valid(CrimsonEruption, a).is_err());
        w.spill_actor_wound(id, true, &[]);
        work(&mut w, BloodMemory, a, Power::Normal);
        w.blood_valid(CrimsonEruption, a).unwrap();
        w.consume_blood(at);
        w.blood_cast(CrimsonEruption, a, Power::Normal, 0, &mut vec![]);
        assert!(w.actor(id).hits_taken > 0);
        assert!(w.blood_bonus(at).is_none());
    }
}
