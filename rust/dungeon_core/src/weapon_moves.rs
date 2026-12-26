//! Attacks that belong to a kind of weapon.
//!
//! Every weapon has two, opened by the skill it answers to: a lunge and a
//! parting cut for a sword, a hook and the blow that follows it for an
//! axe. Each is a blow like any other ([`Blow::Move`]) with its own price
//! and with something it does beside harm: it moves one of the two, takes
//! more than one, or leaves the creature worse placed.
//!
//! The numbers are in `data/weapon_moves.ron`, the words in
//! `data/text/weapon_moves.ron`. Nothing is saved: what a move leaves
//! behind is a place, a wound or an opening, and those are kept already.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::ActorId;
use crate::ai::State;
use crate::combat::{Edge, WeaponStats};
use crate::entity::{EquipSlot, ItemId, ItemKind, ItemLocation};
use crate::fight::Blow;
use crate::geom::{Dir8, GridPos};
use crate::noise::{loud, Sound};
use crate::path;
use crate::perk::Perk;
use crate::rules::{Character, Skill};
use crate::schedule::TURN;
use crate::world::{Event, World};
use crate::wound::Location;

/// A move of some weapon. Saved in replays: new ones go at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WeaponMove {
    Lunge,
    PartingCut,
    SlipPast,
    Throw,
    DriveBack,
    RunThrough,
    Hook,
    Split,
    RingingBlow,
    BoneBreaker,
    FullCircle,
    HalfSword,
    WideCut,
    Fell,
    GroundShaker,
    SendFlying,
    FullDraw,
    TwoArrows,
    SnapShot,
    Skewer,
    BracedShot,
    PointBlank,
    HeadStone,
    LongWhirl,
    Lop,
    FindTheJoint,
    Cast,
    SpikeSide,
    ChainWrap,
    LegSweep,
}

/// What has to be so before a move can be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Needs {
    Reach,
    Gap,
    Side,
    Room,
    Flight,
    Shot,
    Opening,
    /// As for any shot, at something within two tiles.
    Muzzle,
}

impl Needs {
    /// Whether it is made by shooting.
    pub fn is_shot(self) -> bool {
        matches!(self, Self::Shot | Self::Muzzle)
    }
}

/// Whom a move strikes at beside its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Takes {
    #[default]
    One,
    Line,
    Arc,
    Around,
    Pair,
}

/// A row of `data/weapon_moves.ron`, which says what each field means.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRule {
    id: WeaponMove,
    pub stamina: i32,
    /// Hundredths of a turn.
    pub time: u32,
    #[serde(default)]
    pub attack: i32,
    #[serde(default)]
    pub damage: i32,
    #[serde(default)]
    pub pierce: i32,
    pub needs: Needs,
    #[serde(default)]
    pub takes: Takes,
    #[serde(default)]
    pub edge: Option<Edge>,
    #[serde(default)]
    pub at: Option<Location>,
    #[serde(default)]
    pub maims: bool,
    #[serde(default)]
    pub gap: bool,
    #[serde(default)]
    pub commits: bool,
    #[serde(default)]
    push: i32,
    #[serde(default)]
    opens: bool,
    #[serde(default)]
    stagger: u64,
    #[serde(default)]
    breaks: bool,
    #[serde(default)]
    fells: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Arm {
    of: Vec<ItemKind>,
    by: Vec<Skill>,
    moves: Vec<WeaponMove>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    ratings: (u8, u8),
    flight: u32,
    slam: u32,
    weapons: Vec<Arm>,
    moves: Vec<MoveRule>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveWords {
    pub name: String,
    pub label: String,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    no_moves: String,
    other_weapon: String,
    not_yet: String,
    spent: String,
    held: String,
    pit: String,
    reach: String,
    gap: String,
    side: String,
    room: String,
    flight: String,
    shot: String,
    arrows: String,
    muzzle: String,
    another: String,
    opening: String,
    pushed: String,
    slammed: String,
    opened: String,
    too_big: String,
    staggers: String,
    felled: String,
    lies: String,
    steps_back: String,
    steps_in: String,
    slips: String,
    moves: BTreeMap<WeaponMove, MoveWords>,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/weapon_moves.ron")).expect("data/weapon_moves.ron")
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/weapon_moves.ron"))
        .expect("data/text/weapon_moves.ron")
});

/// A move of a weapon, and what opens it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opened {
    pub id: WeaponMove,
    pub rating: u8,
    /// The skills that open it: the best of them counts.
    pub by: &'static [Skill],
}

impl Opened {
    /// "Melee 3", or "Melee or Might 3".
    pub fn need(&self) -> String {
        let names: Vec<&str> = self.by.iter().map(|s| s.name()).collect();
        format!("{} {}", names.join(" or "), self.rating)
    }
}

/// The moves of a weapon, the first and the second.
pub fn moves_of(kind: ItemKind) -> Vec<Opened> {
    let Some(arm) = RULES.weapons.iter().find(|a| a.of.contains(&kind)) else {
        return Vec::new();
    };
    arm.moves
        .iter()
        .zip([RULES.ratings.0, RULES.ratings.1])
        .map(|(id, rating)| Opened {
            id: *id,
            rating,
            by: &arm.by,
        })
        .collect()
}

impl WeaponMove {
    pub fn all() -> impl Iterator<Item = WeaponMove> {
        RULES.moves.iter().map(|m| m.id)
    }

    pub fn rule(self) -> &'static MoveRule {
        RULES
            .moves
            .iter()
            .find(|m| m.id == self)
            .unwrap_or_else(|| panic!("data/weapon_moves.ron: no row for {self:?}"))
    }

    pub fn words(self) -> &'static MoveWords {
        WORDS
            .moves
            .get(&self)
            .unwrap_or_else(|| panic!("data/text/weapon_moves.ron: no words for {self:?}"))
    }

    pub fn name(self) -> &'static str {
        &self.words().name
    }

    /// Its price: "3 stamina, 1.5 turns".
    pub fn price(self) -> String {
        let r = self.rule();
        format!(
            "{} stamina, {} turn{}",
            r.stamina,
            f64::from(r.time) / 100.0,
            if r.time == 100 { "" } else { "s" }
        )
    }

    /// Whether it goes in point first, for the picture.
    pub fn thrusts(self) -> bool {
        self.rule().edge == Some(Edge::Pointed)
            || matches!(self, Self::SlipPast | Self::RunThrough | Self::FindTheJoint)
    }

    /// Whether the weapon leaves the hand.
    pub fn flies(self) -> bool {
        self.rule().needs == Needs::Flight
    }

    /// The weapon as this move uses it.
    pub(crate) fn wields(self, mut w: WeaponStats) -> WeaponStats {
        let r = self.rule();
        w.pierce += r.pierce;
        if let Some(edge) = r.edge {
            w.edge = edge;
            // A thrust hews nothing.
            w.hews = false;
        }
        w
    }
}

impl Character {
    /// Whether this looter has the skill for a move.
    pub fn can_make(&self, m: &Opened) -> bool {
        m.by.iter().any(|s| self.skill(*s) >= m.rating)
    }
}

fn told(line: &str, name: &str) -> String {
    line.replace("{name}", name)
}

impl World {
    /// The moves of the weapon in hand, whether or not the looter has the
    /// skill for them yet.
    pub fn weapon_moves(&self) -> Vec<Opened> {
        self.wielded()
            .0
            .map_or(Vec::new(), |i| moves_of(self.item(i).kind))
    }

    /// Those of them that can be made against a creature now.
    pub(crate) fn moves_against(&self, target: ActorId) -> Vec<WeaponMove> {
        self.weapon_moves()
            .into_iter()
            .map(|m| m.id)
            .filter(|m| self.move_barred(target, *m).is_none())
            .collect()
    }

    /// The nth move of the weapon in hand, or why there is none to make.
    pub fn nth_move(&self, n: usize) -> Result<WeaponMove, String> {
        let m = *self
            .weapon_moves()
            .get(n)
            .ok_or_else(|| WORDS.no_moves.clone())?;
        if self.player().character.can_make(&m) {
            Ok(m.id)
        } else {
            Err(WORDS.not_yet.replace("{need}", &m.need()))
        }
    }

    /// Why a move cannot be made against a creature now.
    pub fn move_barred(&self, target: ActorId, m: WeaponMove) -> Option<String> {
        let r = m.rule();
        let Some(known) = self.weapon_moves().into_iter().find(|o| o.id == m) else {
            return Some(WORDS.other_weapon.clone());
        };
        if !self.player().character.can_make(&known) {
            return Some(WORDS.not_yet.replace("{need}", &known.need()));
        }
        if r.needs.is_shot() {
            if self.must_load() {
                return Some(crate::shooting::words().not_ready.clone());
            }
            if let Some(why) = self.nothing_to_shoot() {
                return Some(why);
            }
        }
        if self.player().stamina < r.stamina {
            return Some(WORDS.spent.replace("{n}", &r.stamina.to_string()));
        }
        if matches!(r.needs, Needs::Gap | Needs::Side | Needs::Room) {
            if self.held_by().is_some() {
                return Some(WORDS.held.clone());
            }
            if self.in_pit() {
                return Some(WORDS.pit.clone());
            }
        }
        let why = match r.needs {
            Needs::Gap => self.way_in(target).is_none().then_some(&WORDS.gap),
            Needs::Flight => (!self.can_throw_at(target)).then_some(&WORDS.flight),
            Needs::Shot if !self.can_shoot(target) => Some(&WORDS.shot),
            Needs::Shot => {
                (r.takes == Takes::Pair && self.shots_left() < 2).then_some(&WORDS.arrows)
            }
            Needs::Muzzle if !self.can_shoot(target) => Some(&WORDS.shot),
            Needs::Muzzle => {
                let far = self.player().pos.distance(self.actor(target).pos) > 2;
                far.then_some(&WORDS.muzzle)
            }
            _ if !self.in_melee_reach(target) => Some(&WORDS.reach),
            Needs::Side => self.way_round(target).is_none().then_some(&WORDS.side),
            Needs::Room => self.way_out(target).is_none().then_some(&WORDS.room),
            Needs::Opening => {
                let a = self.actor(target);
                let caught = a.mind.state.is_unaware() || a.grabbing || self.is_open(target);
                (!caught).then_some(&WORDS.opening)
            }
            Needs::Reach => None,
        }?;
        Some(told(why, self.actor_name(target)).replace("{n}", &RULES.flight.to_string()))
    }

    // ---- where the feet go ---------------------------------------------

    /// Somewhere to be in one stride, with nothing known against it.
    fn footing(&self, at: GridPos) -> bool {
        self.is_passable(at)
            && self.actor_at(at).is_none()
            && self.known_trap_ahead(at).is_none()
            && !self.past_the_edge(at)
            && !self.forbidden_threshold(at)
            && !self.barrier_between(self.player().pos, at)
            && self.levels[at.level]
                .tile(at.x, at.y)
                .level_change()
                .is_none()
    }

    /// The tiles round a place, those nearest to `aim` first. `aim` is
    /// given in halves of a tile, so that it can lie between two.
    fn footings(&self, round: GridPos, aim: (i32, i32)) -> Vec<GridPos> {
        let mut out: Vec<GridPos> = Dir8::ALL
            .into_iter()
            .map(|d| round.offset(d.delta().0, d.delta().1))
            .filter(|p| self.footing(*p))
            .collect();
        out.sort_by_key(|p| {
            let (dx, dy) = (2 * p.x - aim.0, 2 * p.y - aim.1);
            (dx * dx + dy * dy, p.y, p.x)
        });
        out
    }

    /// The tile between the looter and something two tiles off.
    fn way_in(&self, target: ActorId) -> Option<GridPos> {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        if here.level != there.level || here.distance(there) != 2 || !self.is_visible(there) {
            return None;
        }
        self.footings(here, (here.x + there.x, here.y + there.y))
            .into_iter()
            .find(|p| p.is_adjacent(there))
    }

    /// The far side of a creature, or a tile to one side of that.
    fn way_round(&self, target: ActorId) -> Option<GridPos> {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        let (fx, fy) = (2 * there.x - here.x, 2 * there.y - here.y);
        let marked = self.marked_tiles();
        self.footings(there, (2 * fx, 2 * fy))
            .into_iter()
            .find(|p| {
                let (dx, dy) = (p.x - fx, p.y - fy);
                dx * dx + dy * dy <= 1 && !marked.contains(p)
            })
    }

    /// A tile to step back to: off the marks, out of the target's reach
    /// and, where there is a choice, out of everybody's.
    fn way_out(&self, target: ActorId) -> Option<GridPos> {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        let marked = self.marked_tiles();
        let foes = self.adjacent_enemies();
        self.footings(
            here,
            (2 * (2 * here.x - there.x), 2 * (2 * here.y - there.y)),
        )
        .into_iter()
        .filter(|p| !p.is_adjacent(there) && !marked.contains(p))
        .min_by_key(|p| {
            foes.iter()
                .filter(|f| self.actor(**f).pos.is_adjacent(*p))
                .count()
        })
    }

    /// Where the heavy moves the looter can read will come down.
    fn marked_tiles(&self) -> Vec<GridPos> {
        self.coming().into_iter().flat_map(|c| c.tiles).collect()
    }

    fn can_throw_at(&self, target: ActorId) -> bool {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        here.level == there.level
            && (2..=RULES.flight as i32).contains(&(here.distance(there) as i32))
            && self.is_visible(there)
            && self.sight().brightness(there) > 0
            && !self.barrier_between(here, there)
            && path::line_clear((here.x, here.y), (there.x, there.y), |x, y| {
                self.blocks_sight(GridPos::new(here.level, x, y))
            })
    }

    /// The looter's feet in the middle of a move: a step that gives
    /// nobody a free strike.
    fn stride(&mut self, to: GridPos, events: &mut Vec<Event>) {
        let from = self.player().pos;
        self.player_mut().pos = to;
        events.push(Event::ActorMoved {
            actor: ActorId::PLAYER,
            from,
            to,
        });
        let loudness = loud::WALK + self.worn_loud();
        self.make_noise(to, loudness, Sound::Step, ActorId::PLAYER, true, events);
        self.tread(from, false, events);
        self.refresh_sight();
    }

    // ---- making one ----------------------------------------------------

    /// Everything a move strikes at, its target first.
    fn struck_by(&self, target: ActorId, takes: Takes) -> Vec<ActorId> {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        let foe = |id: &ActorId| {
            let a = self.actor(*id);
            *id != target
                && a.alive
                && a.mind.state == State::Hunting
                && self.hand_of(*id).is_none()
                && !self.necro_servant(*id)
        };
        let mut out = vec![target];
        match takes {
            Takes::One => {}
            Takes::Line => {
                let step = |d: i32| d.signum();
                let behind = there.offset(step(there.x - here.x), step(there.y - here.y));
                out.extend(self.actor_at(behind).filter(foe));
            }
            Takes::Arc => {
                let mut ring: Vec<GridPos> = Dir8::ALL
                    .into_iter()
                    .map(|d| here.offset(d.delta().0, d.delta().1))
                    .collect();
                ring.sort_by_key(|p| {
                    let (dx, dy) = (p.x - there.x, p.y - there.y);
                    (dx * dx + dy * dy, p.y, p.x)
                });
                ring.truncate(3);
                let more = ring.into_iter().filter_map(|p| self.actor_at(p));
                out.extend(more.filter(foe));
            }
            Takes::Around => out.extend(self.adjacent_enemies().into_iter().filter(foe)),
            Takes::Pair => {
                let next = self
                    .actors()
                    .map(|(id, _)| id)
                    .filter(|id| *id != ActorId::PLAYER && foe(id) && self.can_shoot(*id))
                    .min_by_key(|id| {
                        let p = self.actor(*id).pos;
                        ((p.x - here.x).pow(2) + (p.y - here.y).pow(2), id.0)
                    });
                out.push(next.unwrap_or(target));
            }
        }
        out
    }

    /// Carries out a move against a creature. Returns its time cost.
    pub(crate) fn make_move(
        &mut self,
        target: ActorId,
        m: WeaponMove,
        events: &mut Vec<Event>,
    ) -> u32 {
        if let Some(why) = self.move_barred(target, m) {
            events.push(Event::Message(why));
            return cost::FREE;
        }
        let r = m.rule();
        self.player_mut().stamina -= r.stamina;
        let there = self.actor(target).pos;
        let name = self.actor(target).kind.name();
        let weapon = self.wielded().0;
        let step = match r.needs {
            Needs::Gap => self.way_in(target).map(|p| (p, &WORDS.steps_in)),
            Needs::Side => self.way_round(target).map(|p| (p, &WORDS.slips)),
            _ => None,
        };
        if let Some((to, line)) = step {
            events.push(Event::Message(told(line, name)));
            self.stride(to, events);
            // What lay under the foot may have ended it there.
            let off = self.player().pos != to || self.in_pit();
            if off || self.over.is_some() || self.player().health.is_down() {
                return r.time;
            }
        }
        if r.needs == Needs::Shot {
            // Turning a bow on one enemy leaves the others an opening.
            for enemy in self.adjacent_enemies() {
                self.creature_attack(enemy, true, events);
            }
        }
        if let (Needs::Flight, Some(item)) = (r.needs, weapon) {
            events.push(Event::Hurled {
                actor: ActorId::PLAYER,
                from: self.player().pos,
                to: there,
                item: Some(item),
                bone: false,
            });
        }
        for id in self.struck_by(target, r.takes) {
            let up = self.over.is_none() && !self.player().health.is_down();
            if up && self.actor(id).alive {
                self.strike_out(id, Blow::Move(m), events);
            }
        }
        if let (Needs::Flight, Some(item)) = (r.needs, weapon) {
            self.lands_there(item, there, name, events);
        }
        if r.commits {
            self.player_mut().fumbled = true;
        }
        if r.push > 0 {
            // The point is still out: what comes on again is not met by it.
            self.player_mut().reach_ready = false;
        }
        if r.needs == Needs::Room && self.over.is_none() && !self.player().health.is_down() {
            if let Some(to) = self.way_out(target) {
                events.push(Event::Message(WORDS.steps_back.clone()));
                self.stride(to, events);
            }
        }
        r.time
    }

    /// A thrown blade comes to rest. One that broke is gone already.
    fn lands_there(&mut self, item: ItemId, at: GridPos, name: &str, events: &mut Vec<Event>) {
        if self.wielded().0 != Some(item) {
            return;
        }
        let what = self.item(item).display_name();
        self.detach(item);
        self.reattach(item, ItemLocation::Ground(at), None);
        // It is out of the looter's hand: there is no second try.
        self.pending = None;
        events.push(Event::Message(
            told(&WORDS.lies, name).replace("{item}", &what),
        ));
        // Javelins are carried by the handful.
        if self.item(item).kind == ItemKind::Javelin {
            let more = self
                .carried_items()
                .into_iter()
                .find(|i| self.item(*i).kind == ItemKind::Javelin && Some(*i) != self.wielded().0);
            if let Some(next) = more.filter(|_| self.wielded().0.is_none()) {
                self.detach(next);
                self.reattach(next, ItemLocation::Equipped(EquipSlot::MainHand), None);
                events.push(Event::Message(WORDS.another.clone()));
            }
        }
    }

    /// What a move does to a creature it hit and did not kill, beside the
    /// harm. `wounded` is whether it did any, `maimed` whether its legs
    /// went with this blow.
    pub(crate) fn move_tells(
        &mut self,
        id: ActorId,
        m: WeaponMove,
        wounded: bool,
        maimed: bool,
        events: &mut Vec<Event>,
    ) {
        let r = m.rule();
        let name = self.actor(id).kind.name();
        if r.breaks && wounded {
            self.shove_breaks(id, events);
        }
        let steady = self.stands_firm(id);
        if steady && (r.push > 0 || r.opens) {
            events.push(Event::Message(told(&WORDS.too_big, name)));
        }
        if steady {
            return;
        }
        if r.opens {
            self.lay_open(id, events);
            events.push(Event::Message(told(&WORDS.opened, name)));
        }
        if r.stagger > 0 && wounded {
            self.actors[id.0 as usize].next_time += r.stagger * TURN / 100;
            events.push(Event::Message(told(&WORDS.staggers, name)));
        }
        if r.fells && maimed {
            self.actors[id.0 as usize].next_time += TURN;
            events.push(Event::Message(told(&WORDS.felled, name)));
        }
        if r.push > 0 {
            self.driven_back(id, r.push, events);
        }
    }

    /// Sends a creature straight back from the looter. Two tiles or more
    /// is hard enough to be hurt by what stops it.
    fn driven_back(&mut self, id: ActorId, tiles: i32, events: &mut Vec<Event>) {
        let name = self.actor(id).kind.name();
        let (here, from) = (self.player().pos, self.actor(id).pos);
        let (dx, dy) = ((from.x - here.x).signum(), (from.y - here.y).signum());
        self.actors[id.0 as usize].grabbing = false;
        self.shove_breaks(id, events);
        let mut to = from;
        for _ in 0..tiles {
            let next = to.offset(dx, dy);
            if !self.is_passable(next) || self.actor_at(next).is_some() {
                break;
            }
            to = next;
        }
        let gone = from.distance(to) as i32;
        if gone > 0 {
            self.actors[id.0 as usize].pos = to;
            events.push(Event::ActorMoved {
                actor: id,
                from,
                to,
            });
            events.push(Event::Message(told(&WORDS.pushed, name)));
        }
        if gone < tiles && tiles > 1 {
            events.push(Event::Message(told(&WORDS.slammed, name)));
            self.hurt_creature(id, RULES.slam, events);
        }
    }

    /// Whether a move carries on into the next enemy with the Cleave perk.
    pub(crate) fn move_cleaves(&self, m: WeaponMove) -> bool {
        let r = m.rule();
        r.takes == Takes::One
            && !r.needs.is_shot()
            && r.needs != Needs::Flight
            && self.perk(Perk::Cleave)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::melee::{Against, PartState};
    use crate::world::{Interaction, InteractionTarget};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    fn rate(w: &mut World, skill: Skill, rating: u8) {
        assert!(w.player_mut().character.set_skill(skill, rating, 999));
    }

    /// Open ground in daylight, a looter who can make every move, and a
    /// weapon in their hand.
    fn armed(kind: ItemKind, seed: u64) -> World {
        let b = Background::Warrior;
        let mut w = World::new_practice(seed, "Tester", b.character(), Some(b));
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = HERE;
        rate(&mut w, Skill::Marksmanship, 4);
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            w.player_mut().equipment[slot.index()] = None;
        }
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        assert!(w.equip(id, EquipSlot::MainHand), "{kind:?} in hand");
        if let Some(shot) = kind.weapon().and_then(|w| w.ammunition()) {
            let bag = w.player_bag().unwrap();
            let into = ItemLocation::Container(bag);
            let shots = w.spawn_item(shot, into).unwrap();
            w.items[shots.0 as usize].count = 20;
            w.items[id.0 as usize].fuel = u32::from(w.wielded().1.load > 0);
        }
        let p = w.player_mut();
        p.stamina = p.stamina_max();
        w.refresh_sight();
        w
    }

    fn foe(w: &mut World, kind: ActorKind, dx: i32, dy: i32) -> ActorId {
        let id = w.spawn_actor(kind, HERE.offset(dx, dy)).unwrap();
        let (now, at) = (w.time, w.player().pos);
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = State::Hunting;
        a.mind.seen_at = now;
        a.mind.last_known = Some(at);
        a.revealed = true;
        // It stands and takes it.
        a.next_time = u64::MAX / 2;
        id
    }

    fn make(w: &mut World, id: ActorId, m: WeaponMove) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Attack(Blow::Move(m)),
        ))
    }

    fn rolls(events: &[Event]) -> usize {
        events
            .iter()
            .filter(|e| matches!(e, Event::Attack(_)))
            .count()
    }

    /// Makes a move on seed after seed until it hits and leaves the
    /// creature standing.
    fn until_hit(
        weapon: ItemKind,
        m: WeaponMove,
        kind: ActorKind,
        at: (i32, i32),
    ) -> (World, ActorId, Vec<Event>) {
        for seed in 0..80 {
            let mut w = armed(weapon, seed);
            let id = foe(&mut w, kind, at.0, at.1);
            let events = make(&mut w, id, m);
            let hit = events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.hit));
            if hit && w.actor(id).alive && w.actor(id).hits_taken > 0 {
                return (w, id, events);
            }
        }
        panic!("{m:?} never wounded a {kind:?}");
    }

    #[test]
    fn every_weapon_has_moves_and_every_move_a_weapon_and_words() {
        for &kind in ItemKind::ALL.iter() {
            let Some(w) = kind.weapon() else { continue };
            let moves = moves_of(kind);
            let bare = matches!(kind, ItemKind::Torch | ItemKind::ProbingPole);
            assert_eq!(moves.is_empty(), bare, "{kind:?}");
            let tool = w.to_hit < 0;
            assert!(tool || moves.len() == 2, "{kind:?}");
            for m in moves {
                assert_eq!(m.id.rule().needs.is_shot(), w.ranged, "{kind:?}");
                assert!(!m.id.name().is_empty());
            }
        }
        for m in WeaponMove::all() {
            assert!(RULES.weapons.iter().any(|a| a.moves.contains(&m)), "{m:?}");
            assert!(m.words().label.contains("{name}"), "{m:?}");
        }
        assert_eq!(RULES.moves.len(), WORDS.moves.len());
    }

    #[test]
    fn a_move_wants_the_skill_the_weapon_and_the_breath() {
        let mut w = armed(ItemKind::Spear, 1);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        let before = w.clone();
        let events = make(&mut w, id, WeaponMove::Hook);
        assert_eq!(rolls(&events), 0, "a spear hooks nothing");
        assert_eq!(w.time, before.time);

        rate(&mut w, Skill::Melee, 2);
        assert!(w.move_barred(id, WeaponMove::DriveBack).is_none());
        let why = w.move_barred(id, WeaponMove::RunThrough).unwrap();
        assert!(why.contains("Melee 3"), "{why}");
        assert_eq!(w.nth_move(0), Ok(WeaponMove::DriveBack));
        assert_eq!(w.nth_move(1), Err(why));

        w.player_mut().stamina = 2;
        assert!(w.move_barred(id, WeaponMove::DriveBack).is_some());
        // A thief's knife answers to a quiet foot as well.
        let thief = Background::Thief.character();
        assert!(moves_of(ItemKind::Dagger).iter().all(|m| thief.can_make(m)));
        assert!(!thief.can_make(&moves_of(ItemKind::Sword)[1]));
    }

    #[test]
    fn a_lunge_closes_two_tiles_and_strikes() {
        let mut w = armed(ItemKind::Sword, 3);
        let id = foe(&mut w, ActorKind::Shambler, 2, 1);
        let events = make(&mut w, id, WeaponMove::Lunge);
        assert_eq!(rolls(&events), 1);
        assert!(w.player().pos != HERE && w.player().pos.is_adjacent(w.actor(id).pos));
        assert!(
            w.move_barred(id, WeaponMove::Lunge).is_some(),
            "there is no room for it from beside"
        );
    }

    #[test]
    fn a_parting_cut_ends_out_of_reach_and_gives_no_free_strike() {
        let mut w = armed(ItemKind::Sword, 3);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        let events = make(&mut w, id, WeaponMove::PartingCut);
        assert_eq!(rolls(&events), 1);
        assert!(!w.player().pos.is_adjacent(w.actor(id).pos));
    }

    #[test]
    fn slipping_past_leaves_a_marked_tile_and_finds_the_gap() {
        let (w, id, events) = until_hit(
            ItemKind::Dagger,
            WeaponMove::SlipPast,
            ActorKind::Shambler,
            (1, 0),
        );
        assert_eq!(w.player().pos, w.actor(id).pos.offset(1, 0));
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("a short blade in the gap 2"))));
        // With a wall of them behind it there is no way round.
        let mut w = armed(ItemKind::Dagger, 1);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        for dy in -1..=1 {
            foe(&mut w, ActorKind::Shambler, 2, dy);
        }
        assert!(w.move_barred(id, WeaponMove::SlipPast).is_some());
    }

    #[test]
    fn a_thrown_knife_lies_where_it_fell_and_is_not_pushed() {
        for seed in 0..12 {
            let mut w = armed(ItemKind::Knife, seed);
            let knife = w.wielded().0.unwrap();
            let id = foe(&mut w, ActorKind::Shambler, 4, 0);
            let at = w.actor(id).pos;
            let events = make(&mut w, id, WeaponMove::Throw);
            assert_eq!(rolls(&events), 1);
            assert_eq!(w.wielded().0, None);
            assert_eq!(w.item(knife).location, ItemLocation::Ground(at));
            assert!(!w.can_push());
        }
        let mut w = armed(ItemKind::Knife, 1);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        assert!(w.move_barred(id, WeaponMove::Throw).is_some());
    }

    #[test]
    fn a_spear_drives_back_and_runs_through() {
        let (w, id, _) = until_hit(
            ItemKind::Spear,
            WeaponMove::DriveBack,
            ActorKind::Shambler,
            (1, 0),
        );
        assert_eq!(w.actor(id).pos, HERE.offset(2, 0));
        // A warden is not to be moved by anybody.
        let mut w = armed(ItemKind::Spear, 1);
        let warden = foe(&mut w, ActorKind::StoneWarden, 1, 0);
        w.move_tells(warden, WeaponMove::DriveBack, true, false, &mut Vec::new());
        assert_eq!(w.actor(warden).pos, HERE.offset(1, 0));

        let mut w = armed(ItemKind::Spear, 1);
        let first = foe(&mut w, ActorKind::Shambler, 1, 1);
        foe(&mut w, ActorKind::Shambler, 2, 2);
        foe(&mut w, ActorKind::Shambler, 1, 0);
        let events = make(&mut w, first, WeaponMove::RunThrough);
        assert_eq!(rolls(&events), 2);
    }

    #[test]
    fn a_hook_opens_and_a_split_wants_an_opening() {
        let mut w = armed(ItemKind::Axe, 1);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        let why = w.move_barred(id, WeaponMove::Split).unwrap();
        assert!(why.contains("too well covered"), "{why}");
        for seed in 0..40 {
            let mut w = armed(ItemKind::Axe, seed);
            let id = foe(&mut w, ActorKind::Shambler, 1, 0);
            make(&mut w, id, WeaponMove::Hook);
            if !w.is_open(id) {
                continue;
            }
            assert_eq!(w.defence_of(id), 6);
            assert!(w.move_barred(id, WeaponMove::Split).is_none());
            make(&mut w, id, WeaponMove::Split);
            assert!(w.player().fumbled && !w.is_open(id));
            return;
        }
        panic!("the hook never caught");
    }

    #[test]
    fn a_ringing_blow_finds_the_head_and_a_bone_breaker_maims() {
        let (w, id, _) = until_hit(
            ItemKind::Mace,
            WeaponMove::RingingBlow,
            ActorKind::Wight,
            (1, 0),
        );
        let hurt = |w: &World, id| {
            w.creature_parts(id)
                .into_iter()
                .filter(|(_, s)| *s != PartState::Whole)
                .collect::<Vec<_>>()
        };
        assert_eq!(hurt(&w, id)[0].0, Location::Head);
        let (w, id, _) = until_hit(
            ItemKind::Mace,
            WeaponMove::BoneBreaker,
            ActorKind::Wight,
            (1, 0),
        );
        assert_eq!(hurt(&w, id)[0].1, PartState::Maimed);
    }

    #[test]
    fn great_weapons_take_their_whole_side() {
        let around = |weapon, m| {
            let mut w = armed(weapon, 5);
            let id = foe(&mut w, ActorKind::StoneWarden, 1, 0);
            for (dx, dy) in [(1, 1), (-1, 0)] {
                foe(&mut w, ActorKind::StoneWarden, dx, dy);
            }
            rolls(&make(&mut w, id, m))
        };
        assert_eq!(around(ItemKind::TwoHandedSword, WeaponMove::FullCircle), 3);
        assert_eq!(around(ItemKind::TwoHandedMace, WeaponMove::GroundShaker), 3);
        assert_eq!(around(ItemKind::TwoHandedAxe, WeaponMove::WideCut), 2);
        let (w, id, _) = until_hit(
            ItemKind::TwoHandedAxe,
            WeaponMove::Fell,
            ActorKind::StoneWarden,
            (1, 0),
        );
        assert!(w.is_maimed(id, Location::Legs));
        let (w, id, _) = until_hit(
            ItemKind::TwoHandedMace,
            WeaponMove::SendFlying,
            ActorKind::Shambler,
            (1, 0),
        );
        assert_eq!(w.actor(id).pos, HERE.offset(3, 0));
    }

    #[test]
    fn a_bow_draws_deep_or_looses_twice() {
        let mut w = armed(ItemKind::Bow, 2);
        let id = foe(&mut w, ActorKind::StoneWarden, 4, 0);
        let had = w.item(w.shots().unwrap()).count;
        assert_eq!(rolls(&make(&mut w, id, WeaponMove::TwoArrows)), 2);
        let left: u32 = w.shots().map_or(0, |a| w.item(a).count);
        assert_eq!(left, had - 2);
        let before = w.time;
        assert_eq!(rolls(&make(&mut w, id, WeaponMove::FullDraw)), 1);
        assert_eq!(w.time - before, 2 * TURN);
    }

    #[test]
    fn a_cast_javelin_is_followed_by_the_next() {
        let mut w = armed(ItemKind::Javelin, 4);
        let bag = w.player_bag().unwrap();
        let next = w.spawn_item(ItemKind::Javelin, ItemLocation::Container(bag));
        let first = w.wielded().0;
        let id = foe(&mut w, ActorKind::StoneWarden, 4, 0);
        assert_eq!(rolls(&make(&mut w, id, WeaponMove::Cast)), 1);
        assert_eq!(w.wielded().0, next);
        assert_ne!(first, next);
        // And after the last one the hand is empty.
        make(&mut w, id, WeaponMove::Cast);
        assert_eq!(w.wielded().0, None);
    }

    #[test]
    fn a_crossbow_let_off_close_throws_its_target_back() {
        let (w, id, _) = until_hit(
            ItemKind::Crossbow,
            WeaponMove::PointBlank,
            ActorKind::StoneWarden,
            (2, 0),
        );
        assert!(w.must_load());
        // A stone warden is too heavy to go anywhere.
        assert_eq!(w.actor(id).pos, HERE.offset(2, 0));
        let mut w = armed(ItemKind::Crossbow, 1);
        let far = foe(&mut w, ActorKind::Wight, 3, 0);
        assert!(w.move_barred(far, WeaponMove::PointBlank).is_some());
        assert!(w.move_barred(far, WeaponMove::BracedShot).is_none());
        let bow = w.wielded().0.unwrap();
        w.items[bow.0 as usize].fuel = 0;
        let why = w.move_barred(far, WeaponMove::BracedShot);
        assert_eq!(why, Some(crate::shooting::words().not_ready.clone()));
    }

    #[test]
    fn the_new_blows_land_where_they_say() {
        for (weapon, m, part) in [
            (ItemKind::Falchion, WeaponMove::Lop, Location::Arms),
            (ItemKind::Quarterstaff, WeaponMove::LegSweep, Location::Legs),
            (ItemKind::Estoc, WeaponMove::FindTheJoint, Location::Body),
        ] {
            let (w, id, _) = until_hit(weapon, m, ActorKind::Wight, (1, 0));
            let (at, state) = w
                .creature_parts(id)
                .into_iter()
                .find(|(_, s)| *s != PartState::Whole)
                .unwrap();
            assert_eq!(at, part, "{m:?}");
            assert!(m != WeaponMove::Lop || state == PartState::Maimed);
        }
        let (w, id, _) = until_hit(
            ItemKind::Flail,
            WeaponMove::ChainWrap,
            ActorKind::Wight,
            (1, 0),
        );
        assert!(w.is_open(id));
    }

    #[test]
    fn nobody_at_peace_is_struck_by_a_wide_swing() {
        let mut w = armed(ItemKind::TwoHandedSword, 5);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        let by = foe(&mut w, ActorKind::Scavenger, -1, 0);
        w.actors[by.0 as usize].mind.state = State::Idle;
        assert_eq!(rolls(&make(&mut w, id, WeaponMove::FullCircle)), 1);
    }

    // ---- what the moves are worth ----------------------------------------

    /// Every weapon against some of the creatures: fights won and wound
    /// points taken, without its moves and with them. Run it with
    /// `cargo test -p dungeon_core --lib -- --ignored --nocapture the_worth`.
    #[test]
    #[ignore = "prints a table"]
    fn the_worth_of_the_moves() {
        use ActorKind::*;
        const N: u64 = 40;
        let score = |(won, hurt): (u32, u32)| {
            format!(
                "{:>3}% {:.1}",
                won * 100 / N as u32,
                f64::from(hurt) / N as f64
            )
        };
        std::thread::scope(|s| {
            let runs: Vec<_> = ItemKind::ALL
                .iter()
                .copied()
                .filter(|k| !moves_of(*k).is_empty())
                .map(|weapon| {
                    s.spawn(move || {
                        let mut line = format!("{:<17}", weapon.name());
                        for kinds in [
                            &[BoneWalker, BoneWalker][..],
                            &[Ghoul, Ghoul],
                            &[Shambler, Shambler, Shambler],
                            &[Wight],
                        ] {
                            let without = score(bouts(weapon, kinds, false, N));
                            let with = score(bouts(weapon, kinds, true, N));
                            line += &format!(" | {} {without} -> {with}", kinds[0].name());
                        }
                        line
                    })
                })
                .collect();
            for run in runs {
                println!("{}", run.join().unwrap());
            }
        });
    }

    /// A move is worth its breath: over all the weapons, a looter who
    /// uses them wins more than one who has only strikes and heavy blows.
    #[test]
    fn the_moves_are_worth_making() {
        let (mut plain, mut with) = (0, 0);
        for weapon in [
            ItemKind::Sword,
            ItemKind::Axe,
            ItemKind::Mace,
            ItemKind::Spear,
        ] {
            plain += bouts(weapon, &[ActorKind::Wight], false, 25).0;
            with += bouts(weapon, &[ActorKind::Wight], true, 25).0;
        }
        assert!(with > plain, "{plain} without, {with} with");
    }

    fn bouts(weapon: ItemKind, kinds: &[ActorKind], moves: bool, n: u64) -> (u32, u32) {
        let mut out = (0, 0);
        for seed in 0..n {
            let mut w = armed(weapon, seed);
            // One who can tell what is coming.
            rate(&mut w, Skill::Detection, 6);
            for (kind, (dx, dy)) in kinds
                .iter()
                .zip(if weapon.weapon().is_some_and(|w| w.ranged) {
                    [(7, 0), (-7, 1), (6, 3)]
                } else {
                    [(3, 0), (-3, 1), (0, 3)]
                })
            {
                let id = foe(&mut w, *kind, dx, dy);
                w.actors[id.0 as usize].next_time = 0;
            }
            for _ in 0..150 {
                if w.player().health.is_down() {
                    break;
                }
                let foes: Vec<ActorId> = w
                    .actors()
                    .skip(1)
                    .filter(|(_, a)| a.alive && a.mind.state != State::Fleeing)
                    .map(|(id, _)| id)
                    .collect();
                if foes.is_empty() {
                    out.0 += 1;
                    break;
                }
                let action = choose(&w, &foes, moves);
                w.perform(action);
            }
            out.1 += w.player().health.wound_points();
        }
        out
    }

    /// A looter who reads heavy moves and answers them, and who may have
    /// the moves of the weapon to do it with.
    fn choose(w: &World, foes: &[ActorId], moves: bool) -> Action {
        use WeaponMove::*;
        let hit = |id: ActorId, b: Blow| {
            Action::Interact(InteractionTarget::Actor(id), Interaction::Attack(b))
        };
        let here = w.player().pos;
        let marked = w.marked_tiles();
        let threat = marked.contains(&here);
        let near: Vec<ActorId> = foes
            .iter()
            .copied()
            .filter(|f| w.in_melee_reach(*f))
            .collect();
        if moves {
            let can = |id: ActorId, m: WeaponMove| w.move_barred(id, m).is_none();
            for &f in foes {
                let open = w.is_open(f);
                let coming = w.coming().iter().any(|c| c.by == f);
                for m in w.weapon_moves().into_iter().map(|o| o.id) {
                    let firm = w.stands_firm(f);
                    let use_it = match m {
                        Lunge => !threat,
                        PartingCut | SlipPast => threat,
                        DriveBack | SendFlying => coming && !firm,
                        RingingBlow => coming,
                        GroundShaker if coming => true,
                        GroundShaker | FullCircle => near.len() > 1 && !threat,
                        WideCut | RunThrough => !threat && w.struck_by(f, m.rule().takes).len() > 1,
                        Hook => !open && !threat && !firm && w.player().stamina >= 5,
                        Split => open,
                        Fell => !open && !threat && !w.is_maimed(f, Location::Legs),
                        BoneBreaker => !threat && w.player().stamina >= 6,
                        HalfSword => !open && !threat,
                        LegSweep => !threat && !firm && !w.is_maimed(f, Location::Legs),
                        Lop => !open && !threat && !w.is_maimed(f, Location::Arms),
                        ChainWrap => !open && !threat && !firm && w.player().stamina >= 5,
                        FindTheJoint | SpikeSide => {
                            let armour = w.combat_stats(f).map_or(0, |c| c.armour);
                            !open && !threat && armour >= 3
                        }
                        Cast => !threat && near.is_empty(),
                        PointBlank => !threat,
                        HeadStone => coming,
                        BracedShot | FullDraw | LongWhirl => {
                            !threat
                                && near.is_empty()
                                && w.player().pos.distance(w.actor(f).pos) > 3
                        }
                        Skewer | TwoArrows => !threat && w.struck_by(f, m.rule().takes).len() > 1,
                        SnapShot => threat,
                        Throw => false,
                    };
                    if use_it && can(f, m) {
                        return hit(f, Blow::Move(m));
                    }
                }
            }
        }
        if threat {
            let turns = w
                .coming()
                .iter()
                .filter(|c| c.tiles.contains(&here))
                .any(|c| {
                    crate::melee::moves_of(w.actor(c.by).kind)
                        .any(|(r, t)| Some(t.name.as_str()) == c.name && r.guard == Against::Turns)
                });
            let out = Dir8::ALL.into_iter().find(|d| {
                let to = here.offset(d.delta().0, d.delta().1);
                !marked.contains(&to) && w.is_passable(to) && w.actor_at(to).is_none()
            });
            return match out {
                Some(d) if !turns => Action::Move(d),
                _ => Action::Guard,
            };
        }
        if w.wielded().1.ranged {
            let nearest = foes
                .iter()
                .copied()
                .filter(|f| w.can_aim_at(*f))
                .min_by_key(|f| here.distance(w.actor(*f).pos));
            return nearest.map_or(Action::Guard, |f| hit(f, Blow::Shot));
        }
        if let Some(open) = near.iter().find(|f| w.is_open(**f)) {
            let heavy = w.player().stamina >= 6;
            return hit(*open, if heavy { Blow::Heavy } else { Blow::Strike });
        }
        near.first()
            .map_or(Action::Guard, |f| hit(*f, Blow::Strike))
    }
}
