//! Fighting: the looter's blows, what creatures do on their turn, wounds
//! taking hold, treatment, and death.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, CheckResult, Difficulty, Modifier};
use crate::combat::{self, AttackRoll, Edge, WeaponStats, UNARMED};
use crate::entity::{Condition, EquipSlot, ItemId, ItemKind, StructureId};
use crate::geom::GridPos;
use crate::light::DIM_LIGHT;
use crate::melee::{Against, Heavy, Shape};
use crate::noise::{loud, Sound};
use crate::path;
use crate::perk::{self, Perk};
use crate::rules::{Attribute, Skill};
use crate::schedule::TURN;
use crate::weapon_moves::WeaponMove;
use crate::world::{Event, World};
use crate::wound::{self, Hurt, Location, Severity, Wound};

/// The way a blow is struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Blow {
    Strike,
    /// +3 damage for 3 stamina (2 with a two-handed weapon) and -2 to the
    /// attacker's own Defence until their next turn.
    Heavy,
    /// -2 to hit; the attacker picks the location.
    Aimed(Location),
    /// An arrow from a bow, or whatever else the weapon in hand shoots.
    /// With a crossbow that is not ready it readies it instead.
    Shot,
    /// A spear's free strike at something stepping up: no stamina.
    Reach,
    /// A free strike through an opening (the Riposte and Cleave perks):
    /// no stamina and no time, and not to be pushed.
    Opening,
    /// A move that belongs to the weapon in hand (`weapon_moves.rs`).
    Move(WeaponMove),
}

impl Blow {
    /// Whether it is an arrow, a bolt or a stone from a sling.
    pub fn is_shot(self) -> bool {
        matches!(self, Blow::Shot) || matches!(self, Blow::Move(m) if m.rule().needs.is_shot())
    }
}

/// A combatant at the instant a blow starts. Never draw an unseen actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Combatant {
    pub id: ActorId,
    pub at: GridPos,
    pub visible: bool,
    pub hits_taken: u32,
}

/// The result of resolving the blow, independent of the words in the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Impact {
    Miss,
    Fumble,
    Deflected,
    Hit(u32),
    Fell,
    Held,
    Freed,
    Graze(i32),
    Wound(Location, Severity),
    Mortal(Location),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Strike {
    pub attacker: Combatant,
    pub defender: Combatant,
    pub blow: Blow,
    pub critical: bool,
    pub impact: Impact,
}

/// A shot can provoke other attacks before the arrow lands. Reserve its
/// place beside its roll and fill in the result at the damage site.
#[derive(Clone, Copy)]
pub(crate) struct StrikeSlot(usize);

impl StrikeSlot {
    pub(crate) fn finish(self, events: &mut [Event], result: Impact) {
        let Event::Strike(strike) = &mut events[self.0] else {
            unreachable!("the strike stays beside its roll")
        };
        strike.impact = result;
    }

    pub(crate) fn creature(self, world: &World, events: &mut [Event]) {
        let Event::Strike(strike) = &mut events[self.0] else {
            unreachable!("the strike stays beside its roll")
        };
        let actor = world.actor(strike.defender.id);
        if !actor.alive {
            strike.impact = Impact::Fell;
        } else if actor.hits_taken > strike.defender.hits_taken {
            strike.impact = Impact::Hit(actor.hits_taken - strike.defender.hits_taken);
        }
    }
}

/// A failed roll the looter may still push: 3 stamina to roll the lower
/// die again.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Pending {
    Attack {
        target: ActorId,
        blow: Blow,
        roll: AttackRoll,
        /// The target had not noticed the looter.
        unaware: bool,
    },
    Force {
        door: StructureId,
        result: CheckResult,
    },
    Shove {
        target: ActorId,
        result: CheckResult,
        defence: i32,
    },
}

/// What made a blow easy to place.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Caught {
    /// It had not noticed the looter.
    pub unaware: bool,
    /// It was wide open after a heavy move.
    pub open: bool,
}

/// How an expedition ended.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DeathReport {
    pub cause: String,
    pub turn: u64,
}

/// What picking the place of a blow takes off the attack.
pub const AIMED: i32 = -2;
/// Stamina a pushed roll costs.
pub const PUSH_STAMINA: i32 = 3;
/// Turns to bandage a light wound, treat a serious one, and stop a death.
pub const BANDAGE_TURNS: u32 = 20;
pub const TREAT_TURNS: u32 = 60;
pub const SAVE_TURNS: u32 = 5;
/// A dressing that will not hold is known a third of the way in: the
/// rest of the time is not spent bleeding over it.
pub const FAILED_DRESSING: u32 = 3;

/// The looter's Defence when caught unawares, as a creature's is.
pub const AMBUSH_DEFENCE: i32 = 6;

/// The most a creature gains for lying deeper than its tier.
pub const OUT_OF_TIER_MOST: i32 = 2;

impl World {
    pub(crate) fn combatant(&self, id: ActorId) -> Combatant {
        let actor = self.actor(id);
        Combatant {
            id,
            at: actor.pos,
            visible: id == ActorId::PLAYER || self.is_visible(actor.pos),
            hits_taken: actor.hits_taken,
        }
    }

    pub(crate) fn record_attack(
        &self,
        from: ActorId,
        to: ActorId,
        blow: Blow,
        roll: &AttackRoll,
        events: &mut Vec<Event>,
    ) -> StrikeSlot {
        events.push(Event::Attack(roll.clone()));
        self.record_strike(from, to, blow, roll, events)
    }

    /// The blow alone, for the picture, without its roll in the log.
    pub(crate) fn record_strike(
        &self,
        from: ActorId,
        to: ActorId,
        blow: Blow,
        roll: &AttackRoll,
        events: &mut Vec<Event>,
    ) -> StrikeSlot {
        let slot = StrikeSlot(events.len());
        events.push(Event::Strike(Strike {
            attacker: self.combatant(from),
            defender: self.combatant(to),
            blow,
            critical: roll.critical,
            impact: if roll.fumble {
                Impact::Fumble
            } else if roll.hit {
                Impact::Deflected
            } else {
                Impact::Miss
            },
        }));
        slot
    }

    // ---- what the looter fights with -----------------------------------

    /// The weapon in hand: the main hand first, then the other, then fists.
    pub fn wielded(&self) -> (Option<ItemId>, WeaponStats) {
        let held = [EquipSlot::MainHand, EquipSlot::OffHand].map(|s| self.held(s));
        let (item, mut weapon) = held
            .into_iter()
            .flatten()
            .find_map(|i| self.item(i).kind.weapon().map(|w| (Some(i), w)))
            .unwrap_or((None, UNARMED));
        if held.contains(&None) {
            weapon.damage += weapon.both;
        }
        (item, weapon)
    }

    fn held(&self, slot: EquipSlot) -> Option<ItemId> {
        self.player().equipment[slot.index()]
    }

    /// Living creatures set on the looter and standing next to them.
    pub fn adjacent_enemies(&self) -> Vec<ActorId> {
        let here = self.player().pos;
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.mind.state == State::Hunting
                    && a.pos.is_adjacent(here)
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// The looter's Defence right now, with what makes it up. Against a
    /// swarm or an arrow only Dodge counts.
    pub fn defence(&self, dodge_only: bool) -> (i32, Vec<Modifier>) {
        let p = self.player();
        let ch = &p.character;
        if p.stamina <= 0 {
            return (6, vec![Modifier::new("exhausted", 0)]);
        }
        if self.surprised {
            return (6, vec![Modifier::new("surprised", 0)]);
        }
        let mut parts = Vec::new();
        let dodge = ch.attribute(Attribute::Agility) as i32 + ch.skill(Skill::Dodge) as i32
            - self.iron_penalty()
            - self.worn_stiff();
        parts.extend(self.stone_stiff());
        if self.arcane_defence() != 0 {
            parts.push(Modifier::new(
                crate::spells::Spell::SpellShield.name(),
                self.arcane_defence(),
            ));
        }
        let (weapon_item, weapon) = self.wielded();
        let shield: i32 = [EquipSlot::MainHand, EquipSlot::OffHand]
            .into_iter()
            .filter_map(|s| self.held(s))
            .map(|i| self.item(i).kind.shield_bonus())
            .sum();
        let can_parry = !dodge_only && (weapon_item.is_some() || shield > 0);
        let parry = ch.attribute(ch.weapon_attribute(&weapon)) as i32
            + ch.skill(Skill::Melee) as i32
            + weapon.parry;
        if can_parry && parry > dodge {
            parts.push(Modifier::new("parry", parry));
        } else {
            parts.push(Modifier::new("dodge", dodge));
        }
        if shield > 0 && !dodge_only {
            parts.push(Modifier::new("shield", shield));
        }
        if self.step_bonus() != 0 && !dodge_only {
            parts.push(Modifier::new("the step", self.step_bonus()));
        }
        if p.guarding {
            parts.push(Modifier::new("guarding", 2));
        }
        if p.fumbled {
            parts.push(Modifier::new("off balance", -2));
        }
        if self.in_pit() {
            parts.push(Modifier::new("down a pit", -2));
        }
        // A load slows the feet, not the sword arm.
        if !(can_parry && parry > dodge) {
            parts.extend(self.burden_modifier());
        }
        let crowd = self.adjacent_enemies().len() as i32 - 1;
        if crowd > 0 {
            parts.push(Modifier::new("outnumbered", -2 * crowd));
        }
        let hurt = p.health.penalty();
        if hurt > 0 {
            parts.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        parts.extend(self.grit_modifier());
        if self.blinded() {
            parts.push(Modifier::new("blinded", -3));
        } else if self.sight().brightness(p.pos) == 0 {
            parts.push(Modifier::new("darkness", -3));
        }
        (6 + parts.iter().map(|m| m.value).sum::<i32>(), parts)
    }

    /// What the looter adds to an attack on a target with a kind of blow.
    pub fn attack_parts(&self, target: ActorId, blow: Blow) -> Vec<Modifier> {
        let p = self.player();
        let ch = &p.character;
        let (item, weapon) = self.wielded();
        // A blade that leaves the hand goes by the eye or by the arm.
        let thrown = matches!(blow, Blow::Move(m) if m.flies())
            && ch.skill(Skill::Marksmanship) > ch.skill(Skill::Melee);
        let skill = if blow.is_shot() || thrown {
            Skill::Marksmanship
        } else if item.is_none() {
            Skill::Might
        } else {
            Skill::Melee
        };
        let attribute = if skill == Skill::Melee {
            ch.weapon_attribute(&weapon)
        } else {
            skill.attribute()
        };
        let mut parts = vec![
            Modifier::new(attribute.name(), ch.attribute(attribute) as i32),
            Modifier::new(skill.name(), ch.skill(skill) as i32),
        ];
        if let Some(item) = item {
            let quality = self.item(item).quality.map_or(0, |q| q.modifier());
            if quality != 0 {
                parts.push(Modifier::new(self.item(item).display_name(), quality));
            }
        }
        if weapon.to_hit != 0 {
            parts.push(Modifier::new("tool as a weapon", weapon.to_hit));
        }
        let off_hand_full =
            self.held(EquipSlot::OffHand).is_some() && self.held(EquipSlot::OffHand) != item;
        if weapon.two_handed && off_hand_full {
            parts.push(Modifier::new("one-handed grip", -2));
        }
        let short = weapon.strong as i32 - ch.attribute(Attribute::Strength) as i32;
        if short > 0 {
            parts.push(Modifier::new("too strong a weapon", -short));
        }
        if ch.fear() >= 2 {
            parts.push(Modifier::new("haunted by dread", -1));
        }
        if let Blow::Aimed(at) = blow {
            if self.known_weak_part(target) == Some(at) {
                parts.push(Modifier::new("aimed at its weak part", weapon.aim));
            } else {
                parts.push(Modifier::new("aimed", AIMED + weapon.aim));
            }
        }
        if let Blow::Move(m) = blow {
            if m.rule().attack != 0 {
                parts.push(Modifier::new(m.name(), m.rule().attack));
            }
        }
        if self.in_pit() && !blow.is_shot() {
            parts.push(Modifier::new("striking up from a pit", -2));
        }
        let hurt = p.health.penalty();
        if hurt > 0 {
            parts.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        parts.extend(self.grit_modifier());
        parts.extend(self.saddle_modifier(blow.is_shot()));
        // A lord met with the thing it cannot bear.
        if let Some(bane) = self.bane_in_hand(target) {
            parts.push(Modifier::new(bane, 3));
        }
        // The Wyrm with its whole name said to its face.
        let named = self.wyrm_name_eases(target);
        if named != 0 {
            parts.push(Modifier::new("its true name spoken", named));
        }
        let there = self.actor(target).pos;
        let light = self.sight().brightness(there);
        if blow.is_shot() {
            let far = weapon.too_far(p.pos.distance(there) as i32);
            if far > 0 {
                parts.push(Modifier::new("range", -far));
            }
            if light <= DIM_LIGHT {
                parts.push(Modifier::new("dim light", -1));
            }
        } else if light == 0 {
            parts.push(Modifier::new("darkness", -3));
        }
        if weapon.close != 0 && p.pos.is_adjacent(there) {
            parts.push(Modifier::new("inside the point", weapon.close));
        }
        if self.blinded() && !parts.iter().any(|m| m.label == "darkness") {
            parts.push(Modifier::new("blinded", -3));
        }
        parts
    }

    /// Chance in percent that a blow lands.
    pub fn attack_chance(&self, target: ActorId, blow: Blow) -> u32 {
        let bonus = self
            .attack_parts(target, blow)
            .iter()
            .map(|m| m.value)
            .sum();
        combat::hit_chance(bonus, self.defence_of(target))
    }

    fn stamina_for(&self, blow: Blow) -> i32 {
        let (_, weapon) = self.wielded();
        match blow {
            Blow::Strike | Blow::Shot => 1,
            Blow::Heavy if weapon.two_handed => 2,
            Blow::Heavy => 3,
            Blow::Aimed(_) => 2,
            Blow::Move(m) => m.rule().stamina,
            Blow::Reach | Blow::Opening => 0,
        }
    }

    /// True if the target can be struck from where the looter stands:
    /// next to them, or as far off as the weapon reaches in a clear line.
    /// A hand of the looter's own leans out of the way of the shaft.
    pub fn in_melee_reach(&self, target: ActorId) -> bool {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        if here.level != there.level {
            return false;
        }
        if here.is_adjacent(there) {
            return true;
        }
        let (dx, dy) = ((there.x - here.x).abs(), (there.y - here.y).abs());
        dx.max(dy) <= self.wielded().1.tiles()
            && path::line_clear((here.x, here.y), (there.x, there.y), |x, y| {
                let cell = GridPos::new(here.level, x, y);
                let stands = self.actor_at(cell);
                let body = stands.is_some_and(|a| a != target && self.hand_of(a).is_none());
                !self.is_passable(cell) || body
            })
    }

    // ---- the looter attacks --------------------------------------------

    /// Carries out a blow or a shot at a creature. Returns its time cost.
    pub(crate) fn player_attack(
        &mut self,
        target: ActorId,
        blow: Blow,
        events: &mut Vec<Event>,
    ) -> u32 {
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        if self.hand_of(target).is_some() {
            return fail("They are in your pay. Tell them to go if you want them gone.");
        }
        if target == ActorId::PLAYER || !self.actor(target).alive {
            return fail("There is nothing there to strike.");
        }
        let health = &self.player().health;
        if health.is_down() || health.stabilised {
            return fail("You are in no state to fight.");
        }
        if let Blow::Move(m) = blow {
            return self.make_move(target, m, events);
        }
        let (_, weapon) = self.wielded();
        if blow == Blow::Shot {
            if !weapon.ranged {
                return fail(&crate::shooting::words().nothing);
            }
            if self.must_load() {
                return self.load_weapon(events);
            }
            if let Some(why) = self.nothing_to_shoot() {
                return fail(&why);
            }
            if !self.can_shoot(target) {
                return fail("You have no clear shot.");
            }
        } else {
            if weapon.ranged {
                return fail(&crate::shooting::words().no_club);
            }
            if !self.in_melee_reach(target) {
                return fail("You can't reach that.");
            }
        }
        let need = self.stamina_for(blow);
        let have = self.player().stamina;
        if matches!(blow, Blow::Heavy | Blow::Aimed(_)) && have < need {
            return fail("You are too spent for that. Strike plainly, or rest.");
        }
        // An exhausted looter can still strike, for nothing.
        self.player_mut().stamina = (have - need).max(0);
        self.strike_out(target, blow, events);
        match blow {
            Blow::Reach | Blow::Opening => cost::FREE,
            // A heavy blow with a one-handed weapon takes no longer.
            _ => weapon.turns_x100,
        }
    }

    /// The blow itself, once it is paid for and known to reach.
    pub(crate) fn strike_out(&mut self, target: ActorId, blow: Blow, events: &mut Vec<Event>) {
        let weapon_item = self.wielded().0;
        let name = self.actor_name(target);
        // Something that has not noticed the looter has a flat Defence
        // of 6 and takes the blow a degree harder.
        let state = self.actor(target).mind.state;
        let unaware = state.is_unaware() && !matches!(blow, Blow::Reach | Blow::Opening);
        let defence = if unaware { 6 } else { self.defence_of(target) };
        // Wide open after a heavy move that did not land: it is had once.
        let open = self.spend_opening(target);
        // A blow at one of a gang is a blow at all of them.
        self.gang_struck(target, events);
        self.court_struck(target, events);
        self.gate_struck(target, events);
        let name = if unaware && self.actor(target).revealed {
            format!("unsuspecting {name}")
        } else if open {
            self.open_name(name)
        } else {
            name.to_string()
        };
        let label = match blow {
            Blow::Strike => format!("You strike at the {name}"),
            Blow::Heavy => format!("You swing hard at the {name}"),
            Blow::Aimed(l) => format!("You aim for the {name}'s {}", l.name()),
            Blow::Shot => format!("You shoot at the {name}"),
            Blow::Reach => {
                let what = weapon_item.map_or("spear", |i| self.item(i).kind.name());
                format!("Your {what} meets the {name}")
            }
            Blow::Opening => format!("You strike at the {name}"),
            Blow::Move(m) => m.words().label.replace("{name}", &name),
        };
        let parts = self.attack_parts(target, blow);
        let roll = combat::roll_attack(&mut self.play_rng, label, parts, defence);
        let slot = self.record_attack(ActorId::PLAYER, target, blow, &roll, events);
        let here = self.player().pos;
        let swing = match blow {
            b if b.is_shot() => self.shot_sound(),
            Blow::Heavy => Sound::SwingHeavy,
            Blow::Move(m) if m.rule().time >= 150 || m.rule().commits => Sound::SwingHeavy,
            _ => Sound::Swing,
        };
        self.make_noise(here, loud::FIGHT, swing, ActorId::PLAYER, true, events);
        self.fight_on = true;
        if unaware {
            // Whatever it was doing, it knows now. The dormant dead are
            // never surprised by whoever woke them; the rest lose a turn.
            self.start_hunting(target, false, events);
            if state != State::Dormant {
                self.actors[target.0 as usize].next_time += TURN;
            }
        }

        if blow == Blow::Heavy {
            // Committed to the swing.
            self.player_mut().fumbled = true;
        }
        if blow.is_shot() {
            self.spend_shot(target, events);
        }
        if blow == Blow::Shot {
            if self.perk(Perk::QuickNock) {
                self.perks.nocked = true;
            }
            // Turning a bow on one enemy leaves the others an opening.
            for enemy in self.adjacent_enemies() {
                self.creature_attack(enemy, true, events);
            }
        }
        if roll.hit {
            let caught = Caught { unaware, open };
            self.land_blow(target, blow, &roll, caught, slot, events);
            self.after_the_blow(target, blow, &roll, events);
        } else {
            let at = self.actor(target).pos;
            self.make_noise(at, 0, Sound::Miss, ActorId::PLAYER, false, events);
            if roll.fumble {
                self.player_mut().fumbled = true;
                events.push(Event::Message(
                    "You overreach and are left off balance.".into(),
                ));
                let rusted = weapon_item.is_some_and(|i| {
                    self.item(i)
                        .quality
                        .is_some_and(|q| q.condition == Condition::Rusted)
                });
                if let (true, Some(item)) = (rusted, weapon_item) {
                    let what = self.item(item).display_name();
                    self.destroy_item(item);
                    events.push(Event::Message(format!("Your {what} snaps.")));
                }
            } else if !matches!(blow, Blow::Reach | Blow::Opening) {
                self.pending = Some(Pending::Attack {
                    target,
                    blow,
                    roll,
                    unaware,
                });
            }
        }
    }

    /// What the perks make of a blow that landed: a pinned leg, or a
    /// stroke carried on into the next enemy.
    fn after_the_blow(
        &mut self,
        target: ActorId,
        blow: Blow,
        roll: &AttackRoll,
        events: &mut Vec<Event>,
    ) {
        let alive = self.actor(target).alive;
        self.came_to_help(target, events);
        if blow.is_shot() && alive && roll.degrees >= 1 && self.perk(Perk::Pin) {
            let name = self.actor(target).kind.name();
            self.actors[target.0 as usize].next_time += TURN;
            self.actors[target.0 as usize].grabbing = false;
            events.push(Event::Message(perk::words().say("pin", &[("name", name)])));
        }
        let swung = match blow {
            Blow::Strike | Blow::Heavy | Blow::Aimed(_) => true,
            Blow::Move(m) => self.move_cleaves(m),
            _ => false,
        };
        if alive || !swung || !self.perk(Perk::Cleave) || self.over.is_some() {
            return;
        }
        let next = self
            .adjacent_enemies()
            .into_iter()
            .find(|e| *e != target && self.hand_of(*e).is_none());
        if let Some(next) = next {
            let name = self.actor(next).kind.name();
            events.push(Event::Message(
                perk::words().say("cleave", &[("name", name)]),
            ));
            self.player_attack(next, Blow::Opening, events);
        }
    }

    /// Riposte: an enemy beside the looter fumbled, and the looter is
    /// inside its guard.
    fn riposte(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let health = &self.player().health;
        let ready = self.perk(Perk::Riposte)
            && !health.is_down()
            && !health.stabilised
            && self.held_by().is_none()
            && !self.wielded().1.ranged
            && self.actor(id).alive
            && self.in_melee_reach(id)
            && self.over.is_none();
        if !ready {
            return;
        }
        let name = self.actor(id).kind.name();
        events.push(Event::Message(
            perk::words().say("riposte", &[("name", name)]),
        ));
        self.player_attack(id, Blow::Opening, events);
    }

    /// Works out the damage of a blow that hit and what it does.
    fn land_blow(
        &mut self,
        target: ActorId,
        blow: Blow,
        roll: &AttackRoll,
        caught: Caught,
        slot: StrikeSlot,
        events: &mut Vec<Event>,
    ) {
        let stats = self.combat_stats(target).expect("creatures have stats");
        let name = self.actor(target).kind.name();
        let (item, weapon) = self.wielded();
        let own = match blow {
            Blow::Move(m) => Some((m, m.rule())),
            _ => None,
        };
        let weapon = own.map_or(weapon, |(m, _)| m.wields(weapon));
        // An aimed edge at a thrall's wrist is aimed at the thread.
        if matches!(blow, Blow::Aimed(_)) && self.cuts_thread(target, weapon.edge, events) {
            slot.finish(events, Impact::Freed);
            return;
        }
        // A crossbow is as strong in anybody's hands.
        let strength = if weapon.load > 0 {
            0
        } else {
            self.player().character.attribute(Attribute::Strength) as i32
        };
        let degrees = roll.degrees as i32 + caught.unaware as i32;
        let part = match own.and_then(|(_, r)| r.at) {
            Some(at) => self.lands_on(target, Blow::Aimed(at), roll.dice),
            None => self.lands_on(target, blow, roll.dice),
        };
        // What makes up the damage, for the log to add up again.
        let mut sum = vec![
            (
                item.map_or("fist", |i| self.item(i).kind.name()),
                weapon.damage,
            ),
            ("Strength", strength),
            ("a clean hit", 2 * degrees),
            ("the heavy swing", if blow == Blow::Heavy { 3 } else { 0 }),
            own.map_or(("", 0), |(m, r)| (m.name(), r.damage)),
            ("hewing at a limb", crate::melee::hewn(&weapon, part)),
        ];
        // A short blade in the back of something that never saw it coming,
        // or in the side of what has left itself open or has its hands full.
        let gap = caught.unaware
            || caught.open
            || self.actor(target).grabbing
            || own.is_some_and(|(_, r)| r.gap);
        sum.push(("a short blade in the gap", if gap { weapon.gap } else { 0 }));
        sum.push(("a whetted edge", self.whetted(item)));
        let damage: i32 = sum.iter().map(|(_, n)| n).sum();
        let at = self.actor(target).pos;
        let thud = match (blow, stats.bone) {
            (b, _) if b.is_shot() => Sound::ArrowHit,
            (_, true) => Sound::HitBone,
            _ => Sound::HitFlesh,
        };
        self.make_noise(at, 0, thud, ActorId::PLAYER, false, events);
        // What the kind of weapon goes past, and what is left to stop it.
        let past = crate::melee::past_armour(&weapon, &stats, degrees);
        let armour = (stats.armour - past).max(0);
        let mut through = damage - armour;
        // Stone turns an edge or a point further; a pickaxe bites.
        let pick = item.is_some_and(|i| self.item(i).kind == ItemKind::Pickaxe);
        let turned = stats.traits.stone && weapon.edge != Edge::Blunt && !pick;
        if turned {
            through -= 3;
        }
        // Against a spirit only the alloy of the old smiths bites whole,
        // and fire by half.
        let alloy = item.is_some_and(|i| {
            let it = self.item(i);
            it.kind.is_dungeon_blade()
                || it
                    .quality
                    .is_some_and(|q| q.material == crate::entity::Material::MagicalAlloy)
        });
        let burning = item.is_some_and(|i| self.item(i).lit);
        // What is dry as tinder takes fire twice over.
        let alight = burning && stats.traits.burns;
        if alight {
            through *= 2;
        }
        let bane = self.bane_in_hand(target);
        if bane.is_some() {
            through *= 2;
        }
        let dealt = if stats.traits.spirit && alloy {
            through
        } else if stats.traits.spirit && burning {
            through / 2
        } else if stats.traits.spirit {
            0
        } else if stats.bone {
            combat::against_bone(through, weapon.edge)
        } else {
            through
        };
        let with = item.map_or("Your fist".to_string(), |i| {
            format!("Your {}", self.item(i).kind.name())
        });
        let mut line = format!("{with} does {}", dealt.max(0));
        if let Some(part) = part {
            line += &format!(" to the {}", part.name());
        }
        let sum: Vec<String> = sum
            .iter()
            .filter(|(_, n)| *n != 0)
            .map(|(what, n)| format!("{what} {n}"))
            .chain((armour > 0).then(|| format!("less {armour} armour")))
            .collect();
        line += &format!(" [{}]", sum.join(", "));
        // A shield between them is all it finds.
        if let Some(took) = self.shield_takes(target, blow, &weapon, damage, part, caught) {
            events.push(Event::Message(format!("{line}. {took}")));
            slot.finish(events, Impact::Deflected);
            return;
        }
        if stats.traits.spirit && alloy {
            line += " (the old alloy bites what steel cannot)";
        } else if stats.traits.spirit && burning {
            line += " (halved: fire is half a weapon against a spirit)";
        } else if stats.traits.spirit {
            line += " (it passes through: plain steel does nothing to a spirit)";
        } else if let Some(bane) = bane {
            line += &format!(" (doubled: {bane})");
        } else if alight {
            line += " (doubled: it burns like tinder)";
        } else if turned {
            line += " (3 turned by the stone)";
        } else if stats.bone && dealt < through {
            line += " (halved: edges and points skitter off bone)";
        } else if stats.bone && weapon.edge == Edge::Blunt {
            line += " (blunt breaks bone in full)";
        }
        line += ". ";
        // Creatures have no stamina to graze away. A blow that ends one
        // is told by the fall and not by how hurt it was.
        let left = {
            let a = self.actor(target);
            (stats.hits + a.extra_hits + self.out_of_tier(target) as u32)
                .saturating_sub(a.hits_taken)
        };
        let hits = match wound::classify(dealt, stats.threshold) {
            Hurt::None => {
                line += &format!("It glances off the {name}.");
                0
            }
            Hurt::Graze(_) | Hurt::Light => {
                line += &if left <= 1 {
                    "It is enough.".to_string()
                } else {
                    format!("The {name} is hurt.")
                };
                1
            }
            Hurt::Serious => {
                line += &if left <= 2 {
                    "It is enough.".to_string()
                } else {
                    format!("The {name} is badly hurt.")
                };
                2
            }
            Hurt::Mortal => {
                line += "A killing blow.";
                stats.hits + self.actor(target).extra_hits + self.out_of_tier(target) as u32
            }
        };
        events.push(Event::Message(line));
        if bane.is_some() {
            self.bane_shown(target, events);
        }
        let hits = if hits > 0 {
            hits + self.venom_bites(target, item, events)
        } else {
            hits
        };
        if hits > 0 {
            self.dulls(item, events);
        }
        let hits = self.blade_wounds(target, item, hits, events);
        let before = self.actor(target).hits_taken;
        self.hurt_creature(target, hits, events);
        slot.creature(self, events);
        let after = self.actor(target);
        let wounded = after.alive && after.hits_taken > before;
        let lamed = self.is_maimed(target, Location::Legs);
        if wounded {
            let maims = matches!(blow, Blow::Aimed(_)) || own.is_some_and(|(_, r)| r.maims);
            self.wound_part(target, part, maims, weapon.edge, hits, events);
            self.sheds_stones(target, before, events);
        }
        if let Some((m, _)) = own.filter(|_| self.actor(target).alive) {
            let lamed = !lamed && self.is_maimed(target, Location::Legs);
            self.move_tells(target, m, wounded, lamed, events);
        }
    }

    /// Takes Hits off a creature, and ends it or tests its nerve.
    pub(crate) fn hurt_creature(&mut self, target: ActorId, hits: u32, events: &mut Vec<Event>) {
        self.hurt_by(target, hits, true, events);
    }

    /// The same, by the looter's doing or by somebody else's: what others
    /// do is not held against the looter, and is told only where it is seen.
    pub(crate) fn hurt_by(
        &mut self,
        target: ActorId,
        hits: u32,
        looters: bool,
        events: &mut Vec<Event>,
    ) {
        if hits == 0 {
            return;
        }
        if let Some(other) = self.thread_takes(target, events) {
            return self.hurt_by(other, hits, looters, events);
        }
        if looters {
            self.mourner_strikes(target, events);
        }
        self.necro_hurt(target, hits, events);
        self.rocked(target);
        let stats = self.combat_stats(target).expect("creatures have stats");
        let kind = self.actor(target).kind;
        let name = kind.name();
        let state = self.actor(target).mind.state;
        let easy = state.is_unaware() || state == State::Fleeing;
        if looters && self.actor(target).mind.state.is_unaware() {
            self.start_hunting(target, false, events);
        }
        let deeper = self.out_of_tier(target) as u32;
        let actor = self.actor(target);
        let severe = hits > 1 || actor.hits_taken + hits >= stats.hits + actor.extra_hits + deeper;
        self.spill_actor_wound(target, severe, events);
        let actor = &mut self.actors[target.0 as usize];
        actor.hits_taken += hits;
        if actor.hits_taken >= stats.hits + actor.extra_hits + deeper {
            actor.alive = false;
            actor.grabbing = false;
            let at = actor.pos;
            let fall = match kind {
                ActorKind::BoneWalker | ActorKind::BarrowHound | ActorKind::BarrowBowman => {
                    Sound::BoneCollapse
                }
                ActorKind::CairnWalker => Sound::RubbleFall,
                ActorKind::RatPack => Sound::RatSqueak,
                _ => Sound::BodyFall,
            };
            self.make_noise(at, 0, fall, ActorId::PLAYER, false, events);
            // How people are put down is learnt by doing it.
            if self.is_visible(at) && (looters || self.gang_of(target).is_none()) {
                self.page_fallen(kind, events);
            }
            let told = match kind {
                ActorKind::RatPack => "The last of the rats scatter into the cracks.".into(),
                ActorKind::BoneWalker => {
                    "The bone-walker falls apart in a clatter of bones.".into()
                }
                ActorKind::Shambler => "The shambler sags, splits and lies still.".into(),
                ActorKind::WaitingHusband => crate::leads::line("groom_falls").into(),
                ActorKind::GhoulKing => crate::below::text().king_falls.clone(),
                ActorKind::HalfHand => crate::odrun::falls().into(),
                _ => {
                    crate::barrow_dead::falls(kind).unwrap_or_else(|| format!("The {name} falls."))
                }
            };
            if looters || self.is_visible(at) {
                events.push(Event::Message(told));
            }
            events.push(Event::ActorDied(target));
            self.guardian_falls(target, events);
            self.lord_falls(target, events);
            self.hand_falls(target, events);
            self.king_falls(target);
            self.key_falls(target, events);
            if looters && !self.necro_servant(target) {
                self.village_hears_of_a_death(kind, easy, events);
            }
            if self.groom_falls(target) {
                // He is not done yet.
            } else if kind == ActorKind::HalfHand {
                self.odrun_falls(at);
            } else if self.risen_falls(target, at, events) {
                // The looter it was lies there again.
            } else if kind.way().is_some() {
                self.beast_falls(target, at);
                match kind {
                    ActorKind::Sheep if looters => self.a_sheep_is_killed(events),
                    ActorKind::Wolf if looters => self.a_wolf_is_killed(events),
                    _ => {}
                }
            } else if !self.necro_servant(target) && !self.gang_drops(target, at) {
                let remains = self.leave_remains(at, kind);
                self.necro_record_fall(target, remains);
            }
            self.barrow_dead_falls(target, at, events);
            self.gang_morale(target, true, looters, events);
            return;
        }
        // A wraith that is hurt goes back into the stone.
        if kind == ActorKind::Wraith {
            self.wraith_withdraws(target, events);
            return;
        }
        // A serious wound tests the nerve of anything that has one.
        if let (true, Some(morale)) = (hits >= 2, stats.morale) {
            if !self.gang_morale(target, false, looters, events) {
                self.morale_check(target, morale, events);
            }
        }
    }

    /// The nerve of anything that is not one of a gang, which holds or
    /// breaks as one.
    pub(crate) fn morale_check(&mut self, id: ActorId, morale: i32, events: &mut Vec<Event>) {
        let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6);
        if roll > morale {
            let seen = self.is_visible(self.actor(id).pos);
            let now = self.time;
            let actor = &mut self.actors[id.0 as usize];
            actor.mind.state = State::Fleeing;
            actor.mind.seen_at = now;
            actor.grabbing = false;
            if seen {
                events.push(Event::Message(format!(
                    "The {} breaks and runs (morale: rolled {roll} over {morale}).",
                    self.actor(id).kind.name()
                )));
            }
        }
    }

    /// Might against Might to move a creature one tile away, or to tear
    /// free of one that has hold.
    pub(crate) fn player_shove(&mut self, target: ActorId, events: &mut Vec<Event>) -> u32 {
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        if !self.actor(target).alive || !self.player().pos.is_adjacent(self.actor(target).pos) {
            return fail("You can't reach that.");
        }
        if self.player().health.is_down() {
            return fail("You are in no state to fight.");
        }
        if self.player().stamina < 2 {
            return fail("You are too spent to shove anything.");
        }
        self.player_mut().stamina -= 2;
        self.court_struck(target, events);
        self.gate_struck(target, events);
        let stats = self.combat_stats(target).expect("creatures have stats");
        let defence = 7 + stats.might;
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check_against(
            &mut self.play_rng,
            &character,
            Skill::Might,
            defence,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        if result.success {
            self.shove_lands(target, events);
        } else {
            events.push(Event::Message(format!(
                "The {} does not give.",
                self.actor(target).kind.name()
            )));
            if !result.fumble {
                self.pending = Some(Pending::Shove {
                    target,
                    result,
                    defence,
                });
            }
        }
        cost::STEP
    }

    fn shove_lands(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let name = self.actor(target).kind.name();
        let (here, there) = (self.player().pos, self.actor(target).pos);
        let beyond = there.offset(there.x - here.x, there.y - here.y);
        let was_held = self.actor(target).grabbing;
        self.actors[target.0 as usize].grabbing = false;
        self.shove_breaks(target, events);
        let open = |w: &Self, c: GridPos| w.is_passable(c) && w.actor_at(c).is_none();
        if self.perk(Perk::Heave) && open(self, beyond) && !was_held {
            // Two paces back if the ground allows, and down either way.
            let further = beyond.offset(there.x - here.x, there.y - here.y);
            let to = if open(self, further) { further } else { beyond };
            self.actors[target.0 as usize].pos = to;
            self.actors[target.0 as usize].next_time += TURN;
            events.push(Event::ActorMoved {
                actor: target,
                from: there,
                to,
            });
            events.push(Event::Message(
                perk::words().say("heave", &[("name", name)]),
            ));
        } else if self.shoved_over(target, beyond, events) {
            // It is told where it goes.
        } else if open(self, beyond) {
            self.actors[target.0 as usize].pos = beyond;
            events.push(Event::ActorMoved {
                actor: target,
                from: there,
                to: beyond,
            });
            events.push(Event::Message(if was_held {
                format!("You tear free and send the {name} staggering back.")
            } else {
                format!("You shove the {name} back.")
            }));
        } else {
            // Nowhere to go: it goes down and loses a turn.
            self.actors[target.0 as usize].next_time += TURN;
            events.push(Event::Message(if was_held {
                format!("You tear free and slam the {name} down.")
            } else {
                format!("You slam the {name} against what is behind it. It goes down.")
            }));
        }
    }

    /// The creature that has hold of the looter, if any.
    pub fn held_by(&self) -> Option<ActorId> {
        self.actors()
            .find(|(_, a)| a.alive && a.grabbing)
            .map(|(id, _)| id)
    }

    // ---- pushing a roll ------------------------------------------------

    /// True if the last roll failed and may be pushed.
    pub fn can_push(&self) -> bool {
        self.pending.is_some() && self.player().stamina >= PUSH_STAMINA
    }

    /// Rolls the lower die of the last failed roll again, for 3 stamina.
    /// A 1 on the new die is a fumble.
    pub(crate) fn push_roll(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(pending) = self.pending.take() else {
            events.push(Event::Message("There is no roll to push.".into()));
            return cost::FREE;
        };
        if self.player().stamina < PUSH_STAMINA {
            events.push(Event::Message(
                "You have not the strength left to push it.".into(),
            ));
            return cost::FREE;
        }
        self.player_mut().stamina -= PUSH_STAMINA;
        let new = self.play_rng.range(1, 6) as u8;
        let pushed = |old: (u8, u8)| (old.0.max(old.1), new);
        // A 1 on the new die is a fumble whatever the other shows.
        let spoil = |dice: (u8, u8)| if new == 1 { (1, 1) } else { dice };
        events.push(Event::Message(format!(
            "You push the roll for {PUSH_STAMINA} stamina and roll the low die again: a {new}."
        )));
        match pending {
            Pending::Attack {
                target,
                blow,
                roll,
                unaware,
            } => {
                if !self.actor(target).alive {
                    return cost::FREE;
                }
                let dice = spoil(pushed(roll.dice));
                let roll = combat::resolve_attack(roll.label, roll.parts, roll.defence, dice);
                let slot = self.record_attack(ActorId::PLAYER, target, blow, &roll, events);
                if roll.hit {
                    let open = self.caught_open(target);
                    let caught = Caught { unaware, open };
                    self.land_blow(target, blow, &roll, caught, slot, events);
                    self.after_the_blow(target, blow, &roll, events);
                } else if roll.fumble {
                    self.player_mut().fumbled = true;
                    events.push(Event::Message(
                        "You overreach and are left off balance.".into(),
                    ));
                }
            }
            Pending::Force { door, result } => {
                let character = self.player().character.clone();
                let dice = spoil(pushed(result.dice));
                // The standing modifiers are already in the list.
                let result = check::resolve_against(
                    &character,
                    result.skill,
                    result.target,
                    result.difficulty,
                    result.modifiers,
                    dice,
                );
                events.push(Event::Check(result.clone()));
                self.force_outcome(door, &result, events);
            }
            Pending::Shove {
                target,
                result,
                defence,
            } => {
                if !self.actor(target).alive {
                    return cost::FREE;
                }
                let character = self.player().character.clone();
                let dice = spoil(pushed(result.dice));
                let result = check::resolve_against(
                    &character,
                    Skill::Might,
                    defence,
                    None,
                    result.modifiers,
                    dice,
                );
                events.push(Event::Check(result.clone()));
                if result.success {
                    self.shove_lands(target, events);
                }
            }
        }
        cost::FREE
    }

    // ---- creatures act -------------------------------------------------

    /// Something unseen comes at the looter with no fight going on:
    /// Detection at Standard to know it an instant before. True when
    /// the looter is caught unawares. Sixth sense is never caught so.
    fn ambushed(&mut self, events: &mut Vec<Event>) -> bool {
        if self.perk(crate::perk::Perk::SixthSense) {
            return false;
        }
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        let result = crate::check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            crate::check::Difficulty::Standard,
            modifiers,
        );
        let caught = !result.success;
        events.push(Event::Check(result));
        events.push(Event::Message(
            if caught {
                "It is on you before you know it is there."
            } else {
                "A scrape in the dark, an instant early: you turn to meet it."
            }
            .into(),
        ));
        caught
    }

    /// The out-of-tier bonus: a creature whose home is in a maze
    /// district deeper than its own tier gains 1 Attack, Defence and Hit
    /// for each tier of the difference, at most 2.
    pub fn out_of_tier(&self, id: ActorId) -> i32 {
        let actor = self.actor(id);
        let Some(stats) = actor.kind.stats() else {
            return 0;
        };
        self.district_at(actor.mind.home).map_or(0, |d| {
            (d.tier as i32 - stats.tier as i32).clamp(0, OUT_OF_TIER_MOST)
        })
    }

    /// True if a creature can see the looter from where it stands.
    pub fn creature_sees_player(&self, id: ActorId) -> bool {
        let actor = self.actor(id);
        let Some(stats) = actor.kind.stats() else {
            return false;
        };
        // The marked are not the living, to the lesser dead.
        if self.dead_ignore(id) {
            return false;
        }
        if stats.traits.spirit {
            return self.spirit_senses(id);
        }
        let (from, to) = (actor.pos, self.player().pos);
        if from.level != to.level {
            return false;
        }
        let lit = self.carried_light().is_some()
            || self.ambient_light(to.level) > 0
            || self.sight().brightness(to) > 0;
        let range = if lit {
            stats.sight_of_light
        } else {
            stats.sight
        };
        // Fog blinds the dead and the living alike.
        let range = range.min(self.sight_reach(to.level));
        from.distance(to) as i32 <= range
            && path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.blocks_sight(GridPos::new(from.level, x, y))
            })
    }

    /// A creature's attack on the looter. A free strike is one made out
    /// of turn, when the looter turns their back.
    pub(crate) fn creature_attack(&mut self, id: ActorId, free: bool, events: &mut Vec<Event>) {
        self.creature_blow(id, free, None, events);
    }

    /// The same, or a heavy move coming down. True if it landed.
    pub(crate) fn creature_blow(
        &mut self,
        id: ActorId,
        free: bool,
        heavy: Option<Heavy>,
        events: &mut Vec<Event>,
    ) -> bool {
        // Even a free strike needs a hand. A poltergeist only throws.
        if self.over.is_some()
            || !self.actor(id).alive
            || self.actor(id).kind == ActorKind::Poltergeist
        {
            return false;
        }
        // Looters do not hack at a body: they go through its pack.
        if self.player().health.is_down() && self.rob_the_fallen(id, events) {
            return false;
        }
        let kind = self.actor(id).kind;
        let stats = self.combat_stats(id).expect("creatures have stats");
        if (self.mistform() && !stats.traits.spirit)
            || self.barrier_between(self.actor(id).pos, self.player().pos)
        {
            return false;
        }
        // Now and then it puts its whole weight into one, and shows it.
        if !free && heavy.is_none() && !self.actor(id).grabbing && self.winds_up(id, events) {
            return false;
        }
        let name = kind.name();
        let seen = self.is_visible(self.actor(id).pos);
        let who = if seen {
            format!("The {name}")
        } else {
            "Something in the dark".to_string()
        };
        self.last_harm = format!("{} {name}", crate::tools::a_or_an(name));
        // A fight begun from the dark, by something no light falls on,
        // may begin with the looter caught unawares.
        let dark = self.sight().brightness(self.actor(id).pos) == 0;
        let ambush = !free && !self.fight_on && dark && self.ambushed(events);
        self.fight_on = true;
        let at = self.actor(id).pos;
        let shot = heavy.is_some_and(|h| h.rule.shape == Shape::Shot);
        let (loudness, sound) = if shot {
            (loud::WALK, Sound::BowShot)
        } else {
            (loud::FIGHT, Sound::Swing)
        };
        self.make_noise(at, loudness, sound, id, false, events);

        // A shambler that has hold needs no roll.
        if self.actor(id).grabbing {
            events.push(Event::Message(format!(
                "{who} has you fast and crushes you."
            )));
            let location = Location::from_d6(self.play_rng.range(1, 6) as u32);
            let attacker = self.combatant(id);
            let defender = self.combatant(ActorId::PLAYER);
            let impact = if self.arcane_deflect(events) {
                Impact::Deflected
            } else {
                self.hurt_player_with(stats.damage, location, kind, true, events)
            };
            events.push(Event::Strike(Strike {
                attacker,
                defender,
                blow: Blow::Strike,
                critical: false,
                impact,
            }));
            return true;
        }
        let (mut defence, parts) = self.defence(stats.swarm || shot);
        // There are blows no guard is any use against.
        if heavy.is_some_and(|h| h.rule.guard == Against::Breaks) {
            defence -= parts
                .iter()
                .filter(|m| m.label == "guarding")
                .map(|m| m.value)
                .sum::<i32>();
        }
        let defence = if ambush {
            defence.min(AMBUSH_DEFENCE)
        } else {
            defence
        };
        let label = if free {
            format!("{who} strikes as you turn away")
        } else if ambush {
            format!("{who} falls on you unawares")
        } else if let Some(h) = heavy {
            format!("{who} {}", h.text.blow)
        } else {
            format!("{who} strikes at you")
        };
        let mut parts = vec![Modifier::new("Attack", stats.attack)];
        let knell = self.necro_knell_bonus(id);
        if knell != 0 {
            parts.push(Modifier::new(crate::spells::line("knell"), knell));
        }
        let deeper = self.out_of_tier(id);
        if deeper > 0 {
            parts.push(Modifier::new("deeper than its kind", deeper));
        }
        // The dead of a hand's districts strike as they are told to.
        if self.under_command(id) {
            parts.push(Modifier::new(
                "the hand's command",
                crate::hand::COMMAND_ATTACK,
            ));
        }
        // A boar at a run has its weight behind it.
        let mut weight = 0;
        if let Some((charge, damage)) = self.spend_charge(id) {
            parts.push(charge);
            weight = damage;
        }
        let beast = self.actor(id).kind;
        parts.extend(self.dog_harries(beast));
        if let Some(h) = heavy {
            parts.push(Modifier::new(h.text.name.as_str(), h.rule.attack));
            weight += h.rule.damage;
        }
        let roll = combat::roll_attack(&mut self.play_rng, label, parts, defence);
        let blow = if shot { Blow::Shot } else { Blow::Strike };
        let slot = self.record_attack(id, ActorId::PLAYER, blow, &roll, events);
        if !roll.hit {
            self.dog_risks(beast, events);
            self.mount_risks(beast, events);
            if roll.fumble && !shot {
                self.riposte(id, events);
            }
            return false;
        }
        if self.arcane_deflect(events) {
            slot.finish(events, Impact::Deflected);
            return false;
        }
        if stats.grabs && heavy.is_none() {
            slot.finish(events, Impact::Held);
            self.actors[id.0 as usize].grabbing = true;
            events.push(Event::Message(format!(
                "{who} gets its hands on you. You are held: shove it off or kill it."
            )));
            return true;
        }
        let location = Location::from_d6(self.play_rng.range(1, 6) as u32);
        let damage = stats.damage + weight + 2 * roll.degrees as i32;
        let before = self.wound_tally();
        // A spirit's touch is not turned by mail.
        let impact =
            self.hurt_player_with(damage, location, kind, !stats.traits.ignores_armour, events);
        slot.finish(events, impact);
        if stats.grabs && heavy.is_some_and(|h| h.rule.holds) && self.over.is_none() {
            self.actors[id.0 as usize].grabbing = true;
            events.push(Event::Message(format!(
                "{who} has hold of you. Shove it off or kill it."
            )));
        }
        if self.over.is_none() {
            self.deep_touch(id, before, events);
        }
        if kind == ActorKind::MourningShade && self.over.is_none() {
            events.push(Event::Message(
                "Its grief goes into you with the cold.".into(),
            ));
            self.add_dread(crate::spirit::SHADE_DREAD, events);
        }
        true
    }

    /// Applies damage to the looter at a location: armour, then the
    /// wound table.
    pub(crate) fn hurt_player(
        &mut self,
        damage: i32,
        location: Location,
        from: ActorKind,
        events: &mut Vec<Event>,
    ) {
        self.hurt_player_with(damage, location, from, true, events);
    }

    /// Like [`World::hurt_player`]; a fall or falling stone is not
    /// `armoured` against.
    pub(crate) fn hurt_player_with(
        &mut self,
        damage: i32,
        location: Location,
        from: ActorKind,
        armoured: bool,
        events: &mut Vec<Event>,
    ) -> Impact {
        // Nothing sleeps through being hurt.
        if self.asleep_until > self.time {
            self.asleep_until = 0;
            let now = self.time;
            self.player_mut().next_time = now;
            events.push(Event::Message("Pain wakes you.".into()));
        }
        let armour = if armoured {
            self.armour_met(location) + self.iron_armour() + self.stone_skin()
        } else {
            0
        };
        let through = self.blood_share(damage - armour, events);
        let threshold = (self.player().character.wound_threshold()
            - self.player().health.scars as i32
            - self.player().health.chilled as i32)
            .max(1);
        let hurt = wound::classify(through, threshold);
        if hurt != Hurt::None {
            self.necro_wake(events);
        }
        if self.last_service(hurt, events) {
            return Impact::Deflected;
        }
        let wounded = matches!(hurt, Hurt::Light | Hurt::Serious | Hurt::Mortal);
        // A looter who is already down cannot turn or ride a blow: the
        // first one that wounds ends it.
        if wounded && self.player().health.is_down() && self.over.is_none() {
            self.spill_actor_wound(ActorId::PLAYER, true, events);
            let place = location.name();
            events.push(Event::Message(format!(
                "A blow to the {place} where you lie. It is the last."
            )));
            let name = from.name();
            let one = crate::tools::a_or_an(name);
            let cause = format!("Finished where they lay by {one} {name}");
            self.die(cause, events);
            return Impact::Fell;
        }
        if wounded {
            self.rocked(ActorId::PLAYER);
        }
        let place = location.name();
        let stopped = if armour > 0 {
            format!(" ({damage} less {armour} armour)")
        } else {
            String::new()
        };
        match hurt {
            Hurt::None => events.push(Event::Message(format!(
                "A blow to the {place}, and your armour turns it{stopped}."
            ))),
            Hurt::Graze(n) => {
                let p = self.player_mut();
                p.stamina = (p.stamina - n).max(0);
                events.push(Event::Message(format!(
                    "A graze to the {place} for {through}{stopped}: you lose {n} stamina."
                )));
            }
            Hurt::Light => {
                let here = self.player().pos;
                self.make_noise(here, 0, Sound::Hurt, ActorId::PLAYER, false, events);
                events.push(Event::Message(format!(
                    "A blow to the {place} for {through}{stopped}: a light wound. -1 to all checks until it is bandaged."
                )));
                self.add_wound(location, Severity::Light, events);
            }
            Hurt::Serious => {
                let effect = match location {
                    Location::Head => "You are stunned and lose a turn.",
                    Location::Body | Location::Arms => "You are bleeding.",
                    Location::Legs => "You can barely walk: every step costs double.",
                };
                events.push(Event::Message(format!(
                    "A blow to the {place} for {through}{stopped}, over your wound threshold of {threshold}: a serious wound. {effect}"
                )));
                self.add_wound(location, Severity::Serious, events);
                if location == Location::Head {
                    self.player_mut().next_time += TURN;
                }
            }
            Hurt::Mortal => {
                events.push(Event::Message(format!(
                    "A blow to the {place} for {through}{stopped}, twice your wound threshold of {threshold}: a mortal wound."
                )));
                self.add_wound(location, Severity::Serious, events);
                self.fall_dying(events);
            }
        }
        // Some wounds bring more with them.
        if wounded && self.over.is_none() {
            self.wound_effects(from, events);
        }
        let impact = match hurt {
            Hurt::None => Impact::Deflected,
            Hurt::Graze(n) => Impact::Graze(n),
            Hurt::Light => Impact::Wound(location, Severity::Light),
            Hurt::Serious => Impact::Wound(location, Severity::Serious),
            Hurt::Mortal => Impact::Mortal(location),
        };
        // A bite that breaks the skin may carry sickness.
        if from == ActorKind::RatPack
            && through * 2 > threshold
            && !self.player().health.diseased
            && self.play_rng.range(1, 6) == 1
        {
            if self.perk(Perk::IronGut) {
                events.push(Event::Message(perk::words().say("iron_gut", &[])));
                return impact;
            }
            self.player_mut().health.diseased = true;
            events.push(Event::Message(
                "The bite burns. Rat bites carry sickness: you will be weaker each dawn until it is treated.".into(),
            ));
        }
        impact
    }

    pub(crate) fn add_wound(
        &mut self,
        location: Location,
        severity: Severity,
        events: &mut Vec<Event>,
    ) {
        self.spill_actor_wound(ActorId::PLAYER, severity != Severity::Light, events);
        self.record_wound(Wound {
            location,
            severity,
            treated: false,
        });
        if self.player().health.wound_points() >= wound::DOWN_AT {
            self.fall_dying(events);
        }
    }

    pub(crate) fn fall_dying(&mut self, events: &mut Vec<Event>) {
        if self.player().health.is_down() {
            return;
        }
        if self.fulfil_pact(events) {
            return;
        }
        // Five turns for each point of Brawn, and five for those with none.
        let brawn = self.player().character.skill(Skill::Brawn) as u32;
        let turns = wound::DYING_TURNS_PER_BRAWN * brawn.max(1);
        let health = &mut self.player_mut().health;
        health.dying = Some(turns);
        health.stabilised = false;
        events.push(Event::Message(format!(
            "You go down. You are dying, and have {turns} turns unless the bleeding is stopped (Healing, Severe)."
        )));
    }

    pub(crate) fn die(&mut self, cause: String, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        self.player_mut().alive = false;
        self.over = Some(DeathReport {
            cause: cause.clone(),
            turn: self.turn(),
        });
        events.push(Event::Died(cause));
    }

    /// Bleeding, dying and sickness, for each whole turn that passed.
    pub(crate) fn suffer(&mut self, turns: u32, dawns: u32, events: &mut Vec<Event>) {
        for remaining in (0..turns).rev() {
            if self.over.is_some() {
                return;
            }
            self.ail(events);
            self.dread_turn(events);
            self.haunt_turn(events);
            if let Some(left) = self.player().health.dying {
                if left <= 1 {
                    events.push(Event::Message("The dark closes in. You die.".into()));
                    let cause = format!("Bled out after being struck down by {}", self.last_harm);
                    self.die(cause, events);
                    return;
                }
                self.player_mut().health.dying = Some(left - 1);
                continue;
            }
            if self.iron_armour() > 0 || !self.player().health.is_bleeding() {
                self.player_mut().health.bleed_clock = 0;
                self.perks.bled = 0;
                continue;
            }
            self.perks.bled += 1;
            if self.perks.bled >= perk::THICK_BLOOD_TURNS && self.perk(Perk::ThickBlood) {
                // Date the dressing to the turn it clotted, even on a long journey.
                self.perks.bled = 0;
                let at = self.turn().saturating_sub(u64::from(remaining)) * TURN;
                self.dress_body_wounds(at);
                self.player_mut().health.bleed_clock = 0;
                events.push(Event::Message(perk::words().say("thick_blood", &[])));
                continue;
            }
            let p = self.player_mut();
            p.health.bleed_clock += 1;
            if p.stamina > 0 {
                if p.health.bleed_clock >= wound::BLEED_STAMINA_TURNS {
                    p.health.bleed_clock = 0;
                    p.stamina -= 1;
                    if p.stamina == 0 {
                        events.push(Event::Message(
                            "You have bled your strength away. The wound will kill you if it is not treated.".into(),
                        ));
                    }
                }
            } else if p.health.bleed_clock >= wound::BLEED_WOUND_TURNS {
                p.health.bleed_clock = 0;
                events.push(Event::Message("Blood loss: a light wound.".into()));
                self.add_wound(Location::Body, Severity::Light, events);
            }
        }
        for _ in 0..dawns {
            if self.player().health.diseased {
                let p = self.player_mut();
                p.health.pool_lost += 2;
                p.stamina = p.stamina.min(p.stamina_max());
                events.push(Event::Message(
                    "The sickness has you weaker this morning: your stamina pool is 2 smaller."
                        .into(),
                ));
            }
        }
    }

    // ---- treatment -----------------------------------------------------

    /// Bandages somewhere on the looter.
    pub fn bandages(&self) -> Vec<ItemId> {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == ItemKind::Bandage)
            .collect()
    }

    /// What treating the worst wound would take: the name of the job,
    /// its difficulty, modifiers, turns and bandages.
    pub fn treatment(&self) -> Option<(&'static str, Difficulty, Vec<Modifier>, u32, usize)> {
        let health = &self.player().health;
        let healing = self.player().character.skill(Skill::Healing);
        let mut modifiers = Vec::new();
        // One bandage a wound, light or serious: what a serious one costs
        // more of is time and skill.
        let (job, difficulty, turns, bandages) = if health.is_down() {
            // Stitch the dying (Healing 6): Hard, and no penalty on oneself.
            if healing < 6 {
                modifiers.push(Modifier::new("treating yourself", -2));
            }
            let difficulty = if healing >= 6 {
                Difficulty::Hard
            } else {
                Difficulty::Severe
            };
            ("Stop the dying", difficulty, SAVE_TURNS, 0)
        } else {
            let wound = health.wounds[health.worst_untreated()?];
            match wound.severity {
                // Field surgeon (Healing 4): serious wounds at Standard.
                Severity::Serious if healing >= 4 => (
                    "Treat a serious wound",
                    Difficulty::Standard,
                    TREAT_TURNS,
                    1,
                ),
                Severity::Serious => ("Treat a serious wound", Difficulty::Hard, TREAT_TURNS, 1),
                Severity::Light => (
                    "Bandage a light wound",
                    Difficulty::Standard,
                    BANDAGE_TURNS,
                    1,
                ),
            }
        };
        let hurt = health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        // Bandaging by feel is poor bandaging.
        modifiers.extend(self.sight_modifier());
        modifiers.extend(self.pace_modifier());
        Some((job, difficulty, modifiers, self.paced(turns), bandages))
    }

    /// Works on the worst wound with Healing.
    pub(crate) fn player_treat(&mut self, events: &mut Vec<Event>) -> u32 {
        // Poison first, if there is an antidote to hand: it will not
        // wait for a quiet moment the way a wound will.
        if self.player().health.poison.is_some() && !self.player().health.is_down() {
            if let Some((antidote, _)) = self.best_tool(ItemKind::Antidote) {
                let item = &mut self.items[antidote.0 as usize];
                if item.count > 1 {
                    item.count -= 1;
                } else {
                    self.destroy_item(antidote);
                }
                self.player_mut().health.poison = None;
                events.push(Event::Message(
                    "You get the antidote down. It is bitter, and it works: the poison is done with you.".into(),
                ));
                return if self.adjacent_enemies().is_empty() {
                    cost::MOVE_ITEM
                } else {
                    cost::MOVE_ITEM_IN_A_FIGHT
                };
            }
        }
        let Some((job, difficulty, modifiers, turns, need)) = self.treatment() else {
            events.push(Event::Message(
                "You have no wound that needs treating.".into(),
            ));
            return cost::FREE;
        };
        if !self.adjacent_enemies().is_empty() && !self.player().health.is_down() {
            events.push(Event::Message("Not with something at your throat.".into()));
            return cost::FREE;
        }
        let bandages = self.bandages();
        if bandages.len() < need {
            events.push(Event::Message(format!(
                "{job} takes {need} bandage{} and you have {}.",
                if need == 1 { "" } else { "s" },
                bandages.len()
            )));
            return cost::FREE;
        }
        for bandage in bandages.into_iter().take(need) {
            self.destroy_item(bandage);
        }
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Healing,
            difficulty,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        let here = self.player().pos;
        self.make_noise(
            here,
            loud::HANDLE,
            Sound::Bandage,
            ActorId::PLAYER,
            true,
            events,
        );
        let health = &mut self.player_mut().health;
        if health.is_down() {
            if result.success {
                health.dying = None;
                health.stabilised = true;
                events.push(Event::Message(
                    "You get the bleeding stopped. You will live, but you are in no state to fight.".into(),
                ));
                // To have been that close to it leaves a mark.
                self.add_dread(crate::dread::MORTAL_WOUND, events);
            } else {
                events.push(Event::Message("Your hands slip. It is not enough.".into()));
            }
            return turns * 100;
        }
        let index = health.worst_untreated().expect("checked by treatment()");
        let wound = health.wounds[index];
        if result.success {
            self.treat_wound(index);
            events.push(Event::Message(format!(
                "The {} wound to the {} is {}.",
                wound.severity.name(),
                wound.location.name(),
                if wound.severity == Severity::Light {
                    "bandaged"
                } else {
                    "cleaned and bound"
                }
            )));
        } else if result.fumble {
            events.push(Event::Message("You make it worse.".into()));
            match wound.severity {
                Severity::Light => self.change_wound_severity(index, Severity::Serious),
                Severity::Serious => self.add_wound(wound.location, Severity::Light, events),
            }
            if self.player().health.wound_points() >= wound::DOWN_AT {
                self.fall_dying(events);
            }
        } else {
            events.push(Event::Message(
                "The dressing will not hold. It will have to be done again.".into(),
            ));
        }
        if result.success {
            turns * 100
        } else {
            turns * 100 / FAILED_DRESSING
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::ItemLocation;
    use crate::geom::Dir8;
    use crate::world::{Interaction, InteractionTarget};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    /// A new looter alone in open grass by day, with nothing else alive.
    fn arena(background: Background, seed: u64) -> World {
        let mut w = World::new_practice(seed, "Tester", background.character(), Some(background));
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = HERE;
        w.refresh_sight();
        w
    }

    fn foe(w: &mut World, kind: ActorKind, dx: i32, dy: i32) -> ActorId {
        let id = w.spawn_actor(kind, HERE.offset(dx, dy)).unwrap();
        hunt(w, id);
        id
    }

    fn hunt(w: &mut World, id: ActorId) {
        let (now, at) = (w.time, w.player().pos);
        let actor = &mut w.actors[id.0 as usize];
        actor.mind.state = State::Hunting;
        actor.mind.seen_at = now;
        actor.mind.last_known = Some(at);
        actor.revealed = true;
    }

    fn strike(w: &mut World, target: ActorId) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(target),
            Interaction::Attack(Blow::Strike),
        ))
    }

    fn strikes(events: &[Event]) -> Vec<Strike> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Strike(s) => Some(*s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn feedback_follows_the_rolls_including_the_riposte() {
        let mut w = arena(Background::Warrior, 165);
        let west = foe(&mut w, ActorKind::BoneWalker, -1, 0);
        let east = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        let north = foe(&mut w, ActorKind::BoneWalker, 0, -1);
        let p = ActorId::PLAYER;
        w.perform(Action::Guard);
        strike(&mut w, west);
        let events = strike(&mut w, west);
        let blows = strikes(&events);
        assert_eq!(
            blows
                .iter()
                .map(|s| (s.attacker.id, s.defender.id, s.impact))
                .collect::<Vec<_>>(),
            [
                (p, west, Impact::Hit(1)),
                (east, p, Impact::Graze(4)),
                (north, p, Impact::Fumble),
                (p, north, Impact::Hit(1)),
            ]
        );
        assert_eq!(blows[0].defender.hits_taken, 1);
        // West was drawing back for a heavy blow, and rolls nothing.
        assert_eq!(w.actor(west).hits_taken, 2);
        assert!(w.is_winding_up(west));
        assert_eq!((w.time(), w.player().stamina), (300, 12));
        assert!(blows
            .iter()
            .all(|s| s.attacker.visible && s.defender.visible));
    }

    #[test]
    fn a_deflected_arrow_keeps_the_tile_before_the_warden_moves() {
        let mut w = arena(Background::Ranger, 7);
        let id = foe(&mut w, ActorKind::StoneWarden, 5, 0);
        w.actor_mut(id).mind.state = State::Dormant;
        let shot = Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Attack(Blow::Shot),
        );
        assert_eq!(strikes(&w.perform(shot))[0].impact, Impact::Hit(1));
        let s = strikes(&w.perform(shot))[0];
        assert_eq!((s.blow, s.impact), (Blow::Shot, Impact::Deflected));
        assert_eq!(s.defender.at, HERE.offset(4, 0));
        assert_eq!(w.actor(id).pos, HERE.offset(3, 0));
        assert_eq!(w.actor(id).hits_taken, 1);
    }

    #[test]
    fn feedback_identifies_the_actual_wound_and_a_killing_blow() {
        let mut w = arena(Background::Mage, 7);
        foe(&mut w, ActorKind::BoneWalker, 1, 0);
        assert_eq!(
            strikes(&w.perform(Action::Wait))[0].impact,
            Impact::Wound(Location::Body, Severity::Light)
        );
        let mut w = arena(Background::Barbarian, 7);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Attack(Blow::Heavy),
        ));
        assert_eq!(strikes(&events)[0].impact, Impact::Fell);
        assert!(!w.actor(id).alive);
    }

    /// Fights it out the plain way: strike what is next to you, push a
    /// miss while there is stamina to spare, guard while they come.
    /// Returns true if the looter is the one left standing.
    fn fight(w: &mut World) -> bool {
        for _ in 0..400 {
            if w.death().is_some() || w.player().health.is_down() {
                return false;
            }
            let foes: Vec<ActorId> = w
                .actors()
                .filter(|(id, a)| *id != ActorId::PLAYER && a.alive)
                .map(|(id, _)| id)
                .collect();
            if foes.is_empty() {
                return true;
            }
            if w.can_push() && w.player().stamina >= 6 {
                w.perform(Action::Push);
                continue;
            }
            match foes.iter().find(|f| w.in_melee_reach(**f)) {
                Some(f) => strike(w, *f),
                None => w.perform(Action::Guard),
            };
        }
        false
    }

    fn wins(background: Background, walkers: usize) -> u32 {
        (0..200)
            .filter(|seed| {
                let mut w = arena(background, *seed);
                for (dx, dy) in [(3, 0), (-3, 1), (0, 3)].into_iter().take(walkers) {
                    foe(&mut w, ActorKind::BoneWalker, dx, dy);
                }
                fight(&mut w)
            })
            .count() as u32
    }

    #[test]
    fn a_strike_from_the_dark_may_catch_the_looter_unawares() {
        let rows: &[&str] = &[
            "############",
            "#@.........#",
            "#..........#",
            "############",
        ];
        let (mut caught, mut ready) = (0, 0);
        for seed in 0..60 {
            let mut w = World::from_rows(rows, Background::Thief, seed);
            let id = w
                .spawn_actor(ActorKind::BoneWalker, GridPos::new(1, 2, 1))
                .unwrap();
            hunt(&mut w, id);
            w.refresh_sight();
            assert_eq!(
                w.sight().brightness(w.actor(id).pos),
                0,
                "the crypt is dark"
            );
            let mut events = Vec::new();
            w.creature_attack(id, false, &mut events);
            let check = events.iter().find_map(|e| match e {
                Event::Check(c) if c.skill == Skill::Detection => Some(c.clone()),
                _ => None,
            });
            let check = check.expect("the first strike from the dark rolls Detection");
            if check.success {
                ready += 1;
            } else {
                caught += 1;
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::Message(m) if m.contains("before you know it"))));
            }
            // Once the fight is on, no more.
            let mut events = Vec::new();
            w.creature_attack(id, false, &mut events);
            assert!(!events
                .iter()
                .any(|e| matches!(e, Event::Check(c) if c.skill == Skill::Detection)));
        }
        assert!(caught > 0 && ready > 0, "{caught} caught, {ready} ready");
        // Sixth sense is never caught.
        let mut w = World::from_rows(rows, Background::Thief, 1);
        while !w.perk(crate::perk::Perk::SixthSense) {
            w.player_mut().character.raise_skill(Skill::Detection);
        }
        let id = w
            .spawn_actor(ActorKind::BoneWalker, GridPos::new(1, 2, 1))
            .unwrap();
        hunt(&mut w, id);
        w.refresh_sight();
        let mut events = Vec::new();
        w.creature_attack(id, false, &mut events);
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::Check(c) if c.skill == Skill::Detection)));
    }

    #[test]
    fn a_new_looter_beats_one_bone_walker_and_loses_to_three() {
        // The rules' own example: a gravedigger with a pickaxe, in the open.
        let background = Background::Gravedigger;
        let (one, three) = (wins(background, 1), wins(background, 3));
        assert!(
            one >= 120,
            "{} won {one} of 200 against one",
            background.name()
        );
        assert!(
            three <= 80,
            "{} won {three} of 200 against three",
            background.name()
        );
    }

    #[test]
    fn every_roll_of_a_fight_is_explained() {
        let mut w = arena(Background::Warrior, 3);
        foe(&mut w, ActorKind::BoneWalker, 1, 0);
        let mut attacks = 0;
        for _ in 0..30 {
            let target = w.adjacent_enemies().first().copied();
            let Some(target) = target else { break };
            for event in strike(&mut w, target) {
                if let Event::Attack(roll) = event {
                    let line = roll.describe();
                    assert!(line.contains("2d6 ("), "{line}");
                    assert!(line.contains("against Defence"), "{line}");
                    assert!(line.ends_with('.'), "{line}");
                    attacks += 1;
                }
            }
            if w.death().is_some() {
                break;
            }
        }
        assert!(attacks >= 2);
    }

    #[test]
    fn rats_leave_the_hale_alone_and_hunt_the_wounded() {
        let mut w = arena(Background::Thief, 5);
        let rats = w
            .spawn_actor(ActorKind::RatPack, HERE.offset(4, 0))
            .unwrap();
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(rats).mind.state, State::Idle);
        w.player_mut().health.wounds.push(Wound {
            location: Location::Legs,
            severity: Severity::Light,
            treated: false,
        });
        w.actors[rats.0 as usize].pos = HERE.offset(4, 0);
        w.perform(Action::Wait);
        assert_eq!(w.actor(rats).mind.state, State::Hunting);
    }

    #[test]
    fn turning_away_gives_a_free_strike_and_stepping_back_does_not() {
        let mut w = arena(Background::Warrior, 9);
        foe(&mut w, ActorKind::BoneWalker, 1, 0);
        let events = w.perform(Action::Move(Dir8::W));
        let free = events
            .iter()
            .any(|e| matches!(e, Event::Attack(r) if r.label.contains("as you turn away")));
        assert!(free, "{events:?}");

        let mut w = arena(Background::Warrior, 9);
        foe(&mut w, ActorKind::BoneWalker, 1, 0);
        let stamina = w.player().stamina;
        let events = w.perform(Action::StepBack(Dir8::W));
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::Attack(r) if r.label.contains("as you turn away"))));
        assert_eq!(w.player().pos, HERE.offset(-1, 0));
        assert!(w.player().stamina < stamina);

        for (stamina, sidestep, moves) in [(0, false, false), (1, false, true), (0, true, true)] {
            let mut w = arena(Background::Warrior, 9);
            foe(&mut w, ActorKind::BoneWalker, 1, 0);
            let perk = crate::perk::Perk::Sidestep;
            if sidestep {
                for _ in 0..perk.rating() {
                    w.player_mut().character.raise_skill(perk.skill());
                }
            }
            assert_eq!(w.perk(perk), sidestep);
            w.player_mut().stamina = stamina;
            let events = w.perform(Action::StepBack(Dir8::W));
            assert_eq!(
                w.player().pos,
                if moves { HERE.offset(-1, 0) } else { HERE }
            );
            assert!(!events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.label.contains("as you turn away"))));
        }
    }

    #[test]
    fn a_shambler_takes_hold_and_a_shove_tears_free() {
        let mut held = None;
        for seed in 0..50 {
            let mut w = arena(Background::Barbarian, seed);
            let shambler = foe(&mut w, ActorKind::Shambler, 1, 0);
            for _ in 0..6 {
                w.perform(Action::Guard);
                if w.held_by().is_some() {
                    break;
                }
            }
            if w.held_by() == Some(shambler) {
                held = Some((w, shambler));
                break;
            }
        }
        let (mut w, shambler) = held.expect("a shambler gets hold within fifty tries");
        // Walking away is not possible: it becomes a try at tearing free.
        let before = w.player().pos;
        let mut free = false;
        for _ in 0..12 {
            let events = w.perform(Action::Move(Dir8::W));
            assert!(events.iter().any(|e| matches!(e, Event::Check(_))) || w.held_by().is_none());
            if w.held_by().is_none() {
                free = true;
                break;
            }
            assert_eq!(w.player().pos, before);
            w.player_mut().stamina = 10;
            w.player_mut().health = wound::Health::default();
        }
        assert!(free);
        assert!(!w.actor(shambler).grabbing);
    }

    #[test]
    fn a_pushed_roll_rolls_the_low_die_again_for_three_stamina() {
        let mut pushed = 0;
        for seed in 0..40 {
            let mut w = arena(Background::Mage, seed);
            let walker = foe(&mut w, ActorKind::BoneWalker, 1, 0);
            w.actors[walker.0 as usize].next_time = 100_000;
            let events = strike(&mut w, walker);
            let Some(Event::Attack(first)) = events.first().cloned() else {
                panic!("no attack in {events:?}")
            };
            if first.hit || first.fumble {
                assert!(!w.can_push());
                continue;
            }
            assert!(w.can_push());
            let (stamina, time) = (w.player().stamina, w.time());
            let events = w.perform(Action::Push);
            assert_eq!(w.player().stamina, stamina - PUSH_STAMINA);
            assert_eq!(w.time(), time, "pushing takes no time");
            let again = events
                .iter()
                .find_map(|e| match e {
                    Event::Attack(r) => Some(r.clone()),
                    _ => None,
                })
                .unwrap();
            let kept = first.dice.0.max(first.dice.1);
            assert!(
                again.dice == (1, 1) || again.dice.0 == kept,
                "{first:?} then {again:?}"
            );
            // Only once.
            assert!(!w.can_push());
            pushed += 1;
        }
        assert!(pushed > 5);
    }

    #[test]
    fn a_spear_meets_what_steps_up_to_it() {
        let mut w = arena(Background::Warrior, 4);
        assert!(w.wielded().1.reach, "the warrior carries a spear");
        let walker = foe(&mut w, ActorKind::BoneWalker, 3, 0);
        let mut met = false;
        for _ in 0..4 {
            let events = w.perform(Action::Guard);
            if events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.label.starts_with("Your spear meets")))
            {
                met = true;
                break;
            }
        }
        assert!(met);
        // And it can strike across a tile.
        w.actors[walker.0 as usize].pos = HERE.offset(2, 0);
        assert!(w.in_melee_reach(walker));
    }

    fn put_in_hand(w: &mut World, kind: ItemKind) -> ItemId {
        let slot = EquipSlot::MainHand;
        w.player_mut().equipment[slot.index()] = None;
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        assert!(w.equip(id, slot));
        id
    }

    #[test]
    fn a_pike_keeps_things_further_off_and_is_bad_up_close() {
        let mut w = arena(Background::Warrior, 4);
        w.player_mut().equipment[EquipSlot::OffHand.index()] = None;
        put_in_hand(&mut w, ItemKind::Pike);
        let walker = foe(&mut w, ActorKind::BoneWalker, 3, 0);
        assert!(w.in_melee_reach(walker));
        let inside = |w: &World| {
            let parts = w.attack_parts(walker, Blow::Strike);
            parts.iter().any(|m| m.label == "inside the point")
        };
        assert!(!inside(&w));
        // It is met before it is adjacent.
        let mut met = None;
        for _ in 0..4 {
            let events = w.perform(Action::Guard);
            if events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.label.starts_with("Your pike meets")))
            {
                met = Some(w.actor(walker).pos.distance(HERE));
                break;
            }
        }
        assert_eq!(met, Some(2));
        w.actors[walker.0 as usize].pos = HERE.offset(1, 0);
        assert!(inside(&w));
        w.actors[walker.0 as usize].pos = HERE.offset(4, 0);
        assert!(!w.in_melee_reach(walker));
    }

    #[test]
    fn a_long_sword_hits_harder_with_both_hands_on_it() {
        let mut w = arena(Background::Warrior, 4);
        w.player_mut().equipment[EquipSlot::OffHand.index()] = None;
        put_in_hand(&mut w, ItemKind::LongSword);
        assert_eq!(w.wielded().1.damage, 5);
        let torch = w.spawn_item(ItemKind::Torch, ItemLocation::Ground(HERE));
        w.detach(torch.unwrap());
        assert!(w.equip(torch.unwrap(), EquipSlot::OffHand));
        assert_eq!(w.wielded().1.damage, 3);
    }

    #[test]
    fn a_shot_spends_an_arrow_and_needs_a_clear_line() {
        let mut w = arena(Background::Ranger, 4);
        assert!(w.wielded().1.ranged, "the ranger carries a bow");
        let rats = foe(&mut w, ActorKind::RatPack, 6, 0);
        w.actors[rats.0 as usize].next_time = 100_000;
        let arrows = w.shots().unwrap();
        let before = w.item(arrows).count;
        assert!(w.can_shoot(rats));
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(rats),
            Interaction::Attack(Blow::Shot),
        ));
        assert!(matches!(&events[0], Event::Attack(r) if r.label.starts_with("You shoot")));
        assert_eq!(w.item(arrows).count, before - 1);
        // A bow is no use at arm's length.
        w.actors[rats.0 as usize].pos = HERE.offset(1, 0);
        let time = w.time();
        strike(&mut w, rats);
        assert_eq!(w.time(), time);
    }

    #[test]
    fn a_bleeding_wound_drains_stamina_until_it_is_treated() {
        let mut w = arena(Background::Gravedigger, 2);
        w.player_mut().health.wounds.push(Wound {
            location: Location::Body,
            severity: Severity::Serious,
            treated: false,
        });
        let stamina = w.player().stamina;
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().stamina, stamina - 2);
        // Treat until it holds; give back the bandage each failure costs.
        let mut bound = false;
        for _ in 0..20 {
            if w.bandages().is_empty() {
                let bag = w.player_bag().unwrap();
                w.spawn_item(ItemKind::Bandage, ItemLocation::Container(bag));
            }
            let (time, had) = (w.time(), w.bandages().len());
            let events = w.perform(Action::Treat);
            assert_eq!(w.bandages().len(), had - 1, "one bandage, serious or not");
            assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
            if !w.player().health.is_bleeding() {
                assert_eq!(w.time() - time, TREAT_TURNS as u64 * TURN);
                let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
                assert_eq!(w.recovery[0], Some(time + 3 * day * TURN));
                bound = true;
                break;
            }
            // What will not hold is known a third of the way in, and
            // that is sooner than blood loss adds a wound.
            const { assert!(TREAT_TURNS / FAILED_DRESSING < wound::BLEED_WOUND_TURNS) };
            assert_eq!(
                w.time() - time,
                (TREAT_TURNS / FAILED_DRESSING) as u64 * TURN
            );
            w.player_mut().stamina = 10;
        }
        assert!(bound);
        let stamina = w.player().stamina;
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        assert!(w.player().stamina >= stamina);
    }

    #[test]
    fn thick_blood_dates_recovery_from_clotting_mid_action() {
        let mut w = arena(Background::Gravedigger, 2);
        assert!(w.player_mut().character.set_skill(Skill::Brawn, 4, 1000));
        w.add_wound(Location::Body, Severity::Serious, &mut vec![]);
        let clot = w.turn() + u64::from(perk::THICK_BLOOD_TURNS);
        w.pass_time(
            (perk::THICK_BLOOD_TURNS + 3) * TURN as u32 + 17,
            &mut vec![],
        );
        assert!(w.turn() > clot);
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        assert_eq!(w.recovery[0], Some((clot + 3 * day) * TURN));
    }

    #[test]
    fn the_dying_die_unless_the_bleeding_is_stopped() {
        let mut w = arena(Background::Warrior, 2);
        let mut events = Vec::new();
        w.last_harm = "a bone-walker".into();
        w.fall_dying(&mut events);
        let turns = w.player().health.dying.unwrap();
        assert_eq!(
            turns,
            wound::DYING_TURNS_PER_BRAWN * (w.player().character.skill(Skill::Brawn) as u32).max(1)
        );
        // The dying cannot fight or guard, only crawl at a third the pace.
        let time = w.time();
        w.perform(Action::Guard);
        assert_eq!(w.time(), time);
        w.perform(Action::Move(Dir8::N));
        assert_eq!(w.time(), time + 3 * TURN);
        let left = turns - 3;
        let mut died = None;
        for _ in 0..left + 1 {
            for e in w.perform(Action::Wait) {
                if let Event::Died(cause) = e {
                    died = Some(cause);
                }
            }
        }
        assert_eq!(
            died.as_deref(),
            Some("Bled out after being struck down by a bone-walker")
        );
        assert_eq!(w.death().unwrap().turn, turns as u64);
        // Nothing more happens to the dead.
        assert!(w.perform(Action::Wait).is_empty());

        // Stopped in time, they live but cannot fight.
        let mut saved = false;
        for seed in 0..60 {
            let mut w = arena(Background::Barbarian, seed);
            // Healing 6 stitches the dying at Hard, with no penalty.
            assert!(w.player_mut().character.set_skill(Skill::Healing, 6, 1000));
            w.fall_dying(&mut Vec::new());
            w.perform(Action::Treat);
            if w.player().health.stabilised {
                assert!(w.player().health.dying.is_none());
                let walker = foe(&mut w, ActorKind::BoneWalker, 1, 0);
                w.actors[walker.0 as usize].next_time = u64::MAX / 2;
                let time = w.time();
                strike(&mut w, walker);
                assert_eq!(w.time(), time);
                saved = true;
                break;
            }
        }
        assert!(saved);
    }

    #[test]
    fn blunt_breaks_bone_and_blades_do_not() {
        // Same arm: a mace does full damage to bone, a sword half. Count
        // the bone-walkers each puts down in two strikes.
        let mut kills = [0u32; 2];
        for (n, kind) in [ItemKind::Mace, ItemKind::Sword].into_iter().enumerate() {
            for seed in 0..100 {
                let mut w = arena(Background::Knight, seed);
                let old = w.player().equipment[EquipSlot::MainHand.index()].unwrap();
                w.destroy_item(old);
                w.spawn_item(kind, ItemLocation::Equipped(EquipSlot::MainHand));
                let walker = foe(&mut w, ActorKind::BoneWalker, 1, 0);
                w.actors[walker.0 as usize].next_time = u64::MAX / 2;
                for _ in 0..2 {
                    if w.actor(walker).alive {
                        strike(&mut w, walker);
                    }
                }
                kills[n] += !w.actor(walker).alive as u32;
            }
        }
        assert!(
            kills[0] > kills[1] * 2,
            "mace {} sword {}",
            kills[0],
            kills[1]
        );
    }

    #[test]
    fn a_warrior_with_a_shield_holds_a_doorway_against_three() {
        // In the doorway of the first barrow's side room they come one
        // at a time; in the open the same three are all on the looter.
        let held = (0..100)
            .filter(|seed| {
                let mut w = World::new_practice(
                    *seed,
                    "Tester",
                    Background::Warrior.character(),
                    Some(Background::Warrior),
                );
                for actor in w.actors.iter_mut().skip(1) {
                    actor.alive = false;
                }
                let door = w
                    .structures
                    .iter()
                    .position(|s| s.kind == crate::entity::StructureKind::Door)
                    .unwrap();
                w.structures[door].state = crate::entity::OpenState::Open;
                w.structures[door].stuck = crate::entity::Stuck::No;
                let at = w.structures[door].pos;
                // The looter stands in the side room, one step back from
                // the door; the dead come at them from the hall.
                w.player_mut().pos = at.offset(-1, 0);
                let lamp = w
                    .carried_items()
                    .into_iter()
                    .find(|i| w.item(*i).kind == ItemKind::Torch)
                    .unwrap();
                w.drop_item(lamp);
                w.items[lamp.0 as usize].lit = true;
                w.refresh_sight();
                // Three in the chamber, the nearest free floor to the
                // door past its first step (furniture stands in the way).
                let mut cells: Vec<GridPos> = (2..8)
                    .flat_map(|dx| (-3..=3).map(move |dy| at.offset(dx, dy)))
                    .filter(|p| w.is_passable(*p))
                    .collect();
                cells.sort_by_key(|p| (p.x - at.x).abs() + (p.y - at.y).abs());
                let mut placed = 0;
                for p in cells {
                    if placed == 3 {
                        break;
                    }
                    if let Some(id) = w.spawn_actor(ActorKind::BoneWalker, p) {
                        hunt(&mut w, id);
                        placed += 1;
                    }
                }
                assert_eq!(placed, 3);
                fight(&mut w)
            })
            .count();
        assert!(held >= 85, "held the doorway {held} times of 100");
    }
}
