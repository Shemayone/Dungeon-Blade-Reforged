//! Necromancy. Bodies are actual structures, consumed once. Servants are actors
//! and both kinds of bearer use ordinary containers, so dropped goods retain
//! their identity, ownership, quality and contents.
use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::combat::CreatureStats;
use crate::container::ContainerId;
use crate::entity::{
    Dressing, EquipSlot, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind,
};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::remains::{Dead, Speaker};
use crate::rite::{Question, RiteRow};
use crate::rules::Skill;
use crate::spells::{Aim, Power, School, Spell};
use crate::world::{Event, World};
use crate::wound::{self, Hurt, Location, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    grasp_damage: Vec<i32>,
    grasp_turns: Vec<u64>,
    defence: i32,
    shroud: u64,
    alarm: u32,
    raise: u64,
    raise_critical: u64,
    warnings: Vec<u64>,
    harvest: u32,
    prepare: u32,
    repair: u32,
    eye_range: u32,
    eye_critical: u32,
    eyes: u64,
    sight: i32,
    blind: u64,
    knell: i32,
    knell_bonus: i32,
    knell_max: i32,
    mark: u64,
    blast: Vec<i32>,
    radius: u32,
    pierce: i32,
    noise: i32,
    cloud: u64,
    service: u64,
    service_range: u32,
    recovery: i32,
    backlash: u64,
    bier: u64,
    stones: u32,
    cargo_size: u32,
    pack_stones: u32,
    follow: u32,
    hunt: u32,
    harvest_rating: u8,
    sturdy: u32,
    swift: u32,
    repair_hits: u32,
}
fn rules() -> &'static Rules {
    static DATA: OnceLock<Rules> = OnceLock::new();
    DATA.get_or_init(|| ron::from_str(include_str!("../../../data/necro.ron")).expect("necro.ron"))
}
#[derive(Deserialize)]
struct Book {
    questions: Vec<String>,
    consent: Vec<String>,
    names: Vec<String>,
    words: BTreeMap<String, String>,
}
fn book() -> &'static Book {
    static DATA: OnceLock<Book> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/necro.ron"
        )))
        .expect("text/necro.ron")
    })
}
fn msg(key: &str) -> String {
    book().words[key].clone()
}
fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(msg(key)));
}
pub fn necro_options(s: Spell) -> &'static [String] {
    match s {
        Spell::SpeakWithTheDead => &book().questions,
        Spell::LastService => &book().consent,
        _ => &[],
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Order {
    Follow,
    Guard,
    Hold,
    Retreat,
    Attack(ActorId),
    Scout(GridPos),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Command {
    Harvest(GridPos),
    SetBones(GridPos),
    SetSkull(GridPos),
    TakeSkull(GridPos),
    Prepare,
    Name,
    Cycle,
    Repair,
    EndEyes,
    Order(ActorId, Order),
    Strike(ActorId, GridPos),
    WaitBier,
    DropBier,
    Recall,
    Carry(GridPos),
    Load(Option<ActorId>, ItemId),
    Unload(Option<ActorId>),
}
impl Command {
    pub fn needs_aim(self) -> bool {
        matches!(
            self,
            Self::Harvest(_)
                | Self::SetBones(_)
                | Self::SetSkull(_)
                | Self::TakeSkull(_)
                | Self::Strike(..)
                | Self::Carry(_)
                | Self::Order(_, Order::Scout(_))
        )
    }
    pub fn aimed(self, p: GridPos) -> Self {
        match self {
            Self::Harvest(_) => Self::Harvest(p),
            Self::SetBones(_) => Self::SetBones(p),
            Self::SetSkull(_) => Self::SetSkull(p),
            Self::TakeSkull(_) => Self::TakeSkull(p),
            Self::Strike(id, _) => Self::Strike(id, p),
            Self::Carry(_) => Self::Carry(p),
            Self::Order(id, Order::Scout(_)) => Self::Order(id, Order::Scout(p)),
            _ => self,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Parts {
    skull: u32,
    torso: u32,
    arms: u32,
    legs: u32,
    heart: u32,
    warrior: u32,
    heavy: u32,
    quick: u32,
    spectral: u32,
    stone: u32,
    bundles: u32,
}
impl Parts {
    fn ready(&self) -> bool {
        self.skull > 0 && self.torso > 0 && self.arms >= 2 && self.legs >= 2 && self.heart > 0
    }
    fn describe(&self) -> String {
        msg("parts")
            .replace("{s}", &self.skull.to_string())
            .replace("{t}", &self.torso.to_string())
            .replace("{a}", &self.arms.to_string())
            .replace("{l}", &self.legs.to_string())
            .replace("{h}", &self.heart.to_string())
    }
    fn take(&mut self, preference: u8) -> Body {
        self.skull -= 1;
        self.torso -= 1;
        self.arms -= 2;
        self.legs -= 2;
        self.heart -= 1;
        // A plain frame saves rare parts for the next rebuilding.
        let use_part = |n: &mut u32, remaining: u32| {
            let yes = *n > 0 && (preference != 1 || *n > remaining);
            *n -= u32::from(yes);
            yes
        };
        let spectral = self.spectral > 0
            && (preference == 2 || self.stone == 0)
            && use_part(&mut self.spectral, self.arms);
        let stone = (!spectral || self.stone + self.spectral > self.arms)
            && use_part(&mut self.stone, self.arms.saturating_sub(self.spectral));
        self.stone = self.stone.min(self.arms);
        self.spectral = self.spectral.min(self.arms - self.stone);
        Body {
            warrior: use_part(&mut self.warrior, self.skull),
            heavy: use_part(&mut self.heavy, self.torso),
            quick: use_part(&mut self.quick, self.legs),
            stone,
            spectral,
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Body {
    warrior: bool,
    heavy: bool,
    quick: bool,
    stone: bool,
    spectral: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Servant {
    id: ActorId,
    until: Option<u64>,
    order: Order,
    source: ActorKind,
    body: Body,
    pack: Option<ContainerId>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Bier {
    at: GridPos,
    until: u64,
    waiting: bool,
    cargo: ContainerId,
    body: Option<StructureId>,
    cap: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Eyes {
    target: Option<ActorId>,
    at: GridPos,
    until: u64,
    reach: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Service {
    target: ActorId,
    until: u64,
    critical: bool,
    reversed: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Necro {
    servants: Vec<Servant>,
    bier: Option<Bier>,
    eyes: Option<Eyes>,
    service: Option<Service>,
    parts: Parts,
    prepared: Option<Body>,
    name: usize,
    preference: u8,
    rebuild: bool,
    // The permanent companion gets a fresh actor. Its pack travels in the parcel.
    travelling: Option<(Body, u32, u32)>,
    pub(crate) travelling_pack: Option<ContainerId>,
    skulls: Vec<GridPos>,
    origins: Vec<(StructureId, ActorKind)>,
    spent: Vec<StructureId>,
    asked: Vec<StructureId>,
    grasp: Vec<(ActorId, u64)>,
    marked: Vec<(ActorId, u64)>,
    furious: Vec<(ActorId, u64)>,
    shroud: u64,
    noticed: Vec<ActorId>,
    blind: u64,
    previous: Option<GridPos>,
}

fn around(p: GridPos) -> impl Iterator<Item = GridPos> {
    Dir8::ALL.into_iter().map(move |d| {
        let (x, y) = d.delta();
        p.offset(x, y)
    })
}
fn near(p: GridPos, q: GridPos, r: u32) -> bool {
    p.level == q.level && p.distance(q) <= r
}
impl Necro {
    /// For the test scripts: every one of these spells at once, with
    /// `foe` as the servant.
    pub(crate) fn qa_all(&mut self, foe: ActorId, at: GridPos, cargo: ContainerId, now: u64) {
        self.shroud = now + 60;
        self.bier = Some(Bier {
            at,
            until: now + 500,
            waiting: false,
            cargo,
            body: None,
            cap: 0,
        });
        self.service = Some(Service {
            target: foe,
            until: now + 100,
            critical: false,
            reversed: false,
        });
        self.eyes = Some(Eyes {
            target: Some(foe),
            at,
            until: now + 30,
            reach: 30,
        });
        self.servants.push(Servant {
            id: foe,
            until: Some(now + 500),
            order: Order::Follow,
            source: ActorKind::RatPack,
            body: Body::default(),
            pack: None,
        });
    }
}
impl Necro {
    /// Whether a body has been made use of already.
    /// Whether a body has given its answer.
    pub(crate) fn has_spoken(&self, body: StructureId) -> bool {
        self.asked.contains(&body)
    }

    pub(crate) fn silence(&mut self, body: StructureId) {
        self.asked.push(body);
    }

    /// Somebody else is laid where a body was.
    pub(crate) fn forget_body(&mut self, body: StructureId) {
        self.spent.retain(|b| *b != body);
        self.asked.retain(|b| *b != body);
        self.origins.retain(|(b, _)| *b != body);
    }

    pub(crate) fn is_spent(&self, body: StructureId) -> bool {
        self.spent.contains(&body)
    }

    /// What the remains were, if somebody saw them fall.
    pub(crate) fn fell(&self, body: StructureId) -> Option<ActorKind> {
        self.origins
            .iter()
            .find(|(b, _)| *b == body)
            .map(|(_, kind)| *kind)
    }
}

impl World {
    pub(crate) fn necro_starter(&mut self) {
        self.magic.necro.parts.skull += 1;
        self.magic.necro.parts.bundles += 1;
    }
    fn servant(&self, id: ActorId) -> Option<&Servant> {
        self.magic.necro.servants.iter().find(|f| f.id == id)
    }
    pub fn necro_servant(&self, id: ActorId) -> bool {
        self.servant(id).is_some()
    }
    pub fn necro_bier(&self) -> Option<GridPos> {
        self.magic.necro.bier.as_ref().map(|b| b.at)
    }
    pub fn necro_rebuilding(&self) -> bool {
        self.magic.necro.rebuild
    }
    pub fn necro_skull(&self, at: GridPos) -> bool {
        self.magic.necro.skulls.contains(&at)
    }
    fn necro_rank(&self) -> u8 {
        self.school_rating(School::Necromancy)
    }
    fn necro_cap(&self) -> usize {
        match self.necro_rank() {
            0..=2 => 1,
            3..=4 => 2,
            5 => 3,
            _ => 4,
        }
    }
    pub(crate) fn companion(&self) -> Option<ActorId> {
        self.magic
            .necro
            .servants
            .iter()
            .find(|f| f.until.is_none())
            .map(|f| f.id)
    }
    fn room_to_raise(&self) -> bool {
        self.magic
            .necro
            .servants
            .iter()
            .filter(|f| f.until.is_some())
            .count()
            < self.necro_cap()
    }
    fn near_space(&self, at: GridPos) -> Option<GridPos> {
        std::iter::once(at)
            .chain(around(at))
            .find(|&p| self.creature_can_enter(p))
    }
    /// Whoever lies at a place and has yet to speak.
    pub(crate) fn body_that_speaks(&self, at: GridPos) -> Option<StructureId> {
        self.necro_body(at, true)
            .filter(|b| !self.magic.necro.asked.contains(b))
    }
    /// A body at a place: with `closed`, one that is still shut in. What
    /// raises, cuts or bursts a body asks for an open one, and is never
    /// given anybody with a name.
    fn necro_body(&self, at: GridPos, closed: bool) -> Option<StructureId> {
        let c = self.levels.get(at.level)?.cell(at.x, at.y)?;
        c.structures.iter().copied().rev().find(|&id| {
            let s = self.structure(id);
            if s.gone || s.hidden || self.magic.necro.spent.contains(&id) {
                return false;
            }
            if s.kind.is_burial() && self.dead_in(id).is_none() || !closed && self.is_named_body(id)
            {
                return false;
            }
            use StructureKind::*;
            match s.kind {
                Remains | DeadLooter | StructureKind::Dressing(crate::entity::Dressing::Bones) => {
                    true
                }
                Coffin | Sarcophagus | Niche | PitGrave => {
                    closed || s.state == OpenState::Open || s.broken
                }
                Grave | Urn => closed,
                _ => false,
            }
        })
    }
    fn origin(&self, body: StructureId) -> ActorKind {
        self.magic
            .necro
            .origins
            .iter()
            .find(|(id, _)| *id == body)
            .map(|p| p.1)
            .unwrap_or(match self.structure(body).kind {
                StructureKind::DeadLooter => ActorKind::RisenLooter,
                StructureKind::Coffin | StructureKind::Sarcophagus => ActorKind::Shambler,
                _ => ActorKind::BoneWalker,
            })
    }
    pub(crate) fn necro_record_fall(&mut self, id: ActorId, remains: Option<StructureId>) {
        let actor = self.actor(id);
        let (kind, p) = (actor.kind, actor.pos);
        if self.necro_servant(id)
            || kind.stats().is_none_or(|s| s.traits.spirit)
            || matches!(
                kind,
                ActorKind::RatPack
                    | ActorKind::UrnSwarm
                    | ActorKind::LichDragon
                    | ActorKind::HandOfTheLich
            )
        {
            return;
        }
        // Keep a body for raising and harvesting without offering a false search.
        // A previous death on this tile keeps its own identity and goods.
        let b = remains.unwrap_or_else(|| self.place_structure(StructureKind::Remains, p, None));
        self.magic.necro.origins.push((b, kind));
    }
    pub(crate) fn use_body(&mut self, b: StructureId) {
        self.magic.necro.spent.push(b);
        let st = self.structure(b);
        if matches!(
            st.kind,
            StructureKind::Remains
                | StructureKind::DeadLooter
                | StructureKind::Dressing(Dressing::Bones | Dressing::OrganJars)
        ) {
            let p = st.pos;
            if let Some(c) = st.container {
                self.drop_cargo(c, p);
            }
            self.structures[b.0 as usize].gone = true;
        }
    }
    fn necro_foe(&self, id: ActorId) -> bool {
        id != ActorId::PLAYER
            && !self.necro_servant(id)
            && self.actor(id).alive
            && self.actor(id).kind.stats().is_some()
            && self.hand_of(id).is_none()
            && !self.sorcery.bound_dead.is_some_and(|(x, _)| x == id)
            && !self.later.called.is_some_and(|(x, _)| x == id)
    }
    pub(crate) fn necro_valid(&self, s: Spell, a: Aim) -> Result<(), String> {
        use Spell::*;
        let n = &self.magic.necro;
        let target = self.actor_at(a.at);
        let servant = target.and_then(|id| self.servant(id));
        if !necro_options(s).is_empty() && a.option as usize >= necro_options(s).len() {
            return Err(msg("invalid"));
        }
        let reason = match s {
            GraspOfTheGrave | DeathKnell if !target.is_some_and(|id| self.necro_foe(id)) => "foe",
            RaiseDead if !self.room_to_raise() => "cap",
            RaiseDead if self.necro_body(a.at, false).is_none() => "remains",
            AssembleUndead if self.companion().is_some() || n.travelling.is_some() => "one",
            AssembleUndead if n.prepared.is_none() => "prepare_first",
            SpeakWithTheDead if self.speaker_at(a.at).is_none() => "silent",
            BorrowedEyes if servant.is_none() && !self.necro_skull(a.at) => "skull",
            CorpseExplosion if servant.is_some_and(|f| f.until.is_none()) => "protected",
            CorpseExplosion if servant.is_none() && self.necro_body(a.at, false).is_none() => {
                "remains"
            }
            LastService if servant.is_none() => "ally",
            LastService if servant.is_some_and(|f| f.until.is_none()) && a.option != 1 => "consent",
            Pallbearers if n.bier.is_some() || self.at_camp() => "no_bier",
            Pallbearers if self.necro_body(a.at, true).is_none() => "burial",
            RaiseDead | AssembleUndead | Pallbearers if self.near_space(a.at).is_none() => "space",
            _ => return Ok(()),
        };
        Err(msg(reason))
    }
    pub fn necro_area(&self, s: Spell, a: Aim) -> Vec<GridPos> {
        if s == Spell::CorpseExplosion {
            self.blast_area(a.at, rules().radius)
        } else {
            vec![a.at]
        }
    }
    fn blast_area(&self, p: GridPos, r: u32) -> Vec<GridPos> {
        let mut area = vec![];
        let d = r as i32;
        for dy in -d..=d {
            for dx in -d..=d {
                let q = p.offset(dx, dy);
                if q.distance(p) <= r
                    && self
                        .levels
                        .get(p.level)
                        .and_then(|l| l.cell(q.x, q.y))
                        .is_some()
                    && crate::path::line_clear((p.x, p.y), (q.x, q.y), |x, y| {
                        self.blocks_sight(GridPos::new(p.level, x, y))
                    })
                {
                    area.push(q);
                }
            }
        }
        area
    }

    pub(crate) fn necro_cast(&mut self, s: Spell, a: Aim, power: Power, events: &mut Vec<Event>) {
        use Spell::*;
        let d = rules();
        let now = self.turn();
        let critical = power == Power::Critical;
        let reverse = power == Power::Reversed;
        let twice = power == Power::Doubled;
        let mult = if twice || critical { 2 } else { 1 };
        let p = a.at;
        let target = self.actor_at(p);
        match s {
            GraspOfTheGrave if reverse => {
                self.magic
                    .necro
                    .grasp
                    .push((ActorId::PLAYER, now + d.grasp_turns[0]));
                say(events, "bound");
            }
            GraspOfTheGrave => {
                if let Some(id) = target {
                    self.grasp(id, twice, events);
                }
                if critical {
                    let foe = around(p)
                        .filter_map(|q| self.actor_at(q))
                        .find(|&id| self.necro_foe(id));
                    if let Some(id) = foe {
                        self.grasp(id, false, events);
                    }
                }
            }
            ShroudOfTheDead | DeathKnell | Pallbearers if reverse => {
                self.magic.necro.shroud = 0;
                let dead: Vec<_> = self
                    .actors()
                    .filter(|(id, x)| {
                        self.necro_foe(*id)
                            && Self::is_the_dead(x.kind)
                            && near(x.pos, self.player().pos, d.alarm)
                    })
                    .map(|(i, _)| i)
                    .collect();
                for id in dead {
                    if s == DeathKnell {
                        self.magic.necro.furious.push((id, now + d.mark));
                    }
                    self.start_hunting(id, false, events);
                }
                say(events, "alarm");
            }
            ShroudOfTheDead => {
                self.magic.necro.shroud = now + d.shroud * mult;
                self.magic.necro.noticed.clear();
                let ids: Vec<_> = self
                    .actors()
                    .filter(|(_, actor)| actor.alive && Self::is_the_dead(actor.kind))
                    .map(|(id, _)| id)
                    .collect();
                for id in ids {
                    if self.actor(id).kind == ActorKind::Wraith
                        && self.play_rng.range(1, 6) > self.necro_rank() as i32
                    {
                        self.magic.necro.noticed.push(id);
                    }
                    if self.necro_shrouded(id) && self.actor(id).mind.state == State::Hunting {
                        self.actor_mut(id).mind.state = State::Idle;
                    }
                }
                say(events, "shroud");
            }
            RaiseDead => {
                if let Some(b) = self.necro_body(p, false) {
                    let turns = if critical {
                        d.raise_critical
                    } else {
                        d.raise * mult
                    };
                    self.raise_body(b, turns, reverse, events);
                    self.blade_minds(-1, "minds_raised", events);
                }
            }
            AssembleUndead => {
                if let Some(body) = self.magic.necro.prepared.take() {
                    self.build_companion(body, 0, d.sturdy + u32::from(critical), reverse, events);
                }
            }
            SpeakWithTheDead => {
                if let Some(b) = self.speaker_at(p) {
                    if let Speaker::Body(id) = b {
                        self.magic.necro.asked.push(id);
                    }
                    self.has_answered(b, false);
                    if reverse {
                        if self.whisperer_comes(None, events) {
                            self.sorcery.unbindable = true;
                            say(events, "whisper");
                        }
                    } else {
                        self.necro_answer(b, a.option, events);
                        if mult == 2 {
                            self.necro_answer(
                                b,
                                (a.option + 1) % book().questions.len() as u8,
                                events,
                            );
                        }
                    }
                }
            }
            BorrowedEyes if reverse => {
                self.magic.necro.blind = now + d.blind;
                self.add_dread(d.blind as i32, events);
                say(events, "blind");
            }
            BorrowedEyes => {
                self.magic.necro.eyes = Some(Eyes {
                    target: target.filter(|id| self.necro_servant(*id)),
                    at: p,
                    until: now + d.eyes * mult,
                    reach: if critical {
                        d.eye_critical
                    } else {
                        d.eye_range
                    },
                });
                say(events, "eyes");
            }
            DeathKnell => {
                let Some(id) = target else { return };
                let kind = self.actor(id).kind;
                if kind == ActorKind::StoneWarden {
                    say(events, "stone");
                    return;
                }
                let allies = self
                    .magic
                    .necro
                    .servants
                    .iter()
                    .filter(|f| self.actor(f.id).alive && self.actor(f.id).pos.is_adjacent(p))
                    .count() as i32;
                let mut dmg = if critical {
                    d.knell_max
                } else {
                    (d.knell + allies * d.knell_bonus).min(d.knell_max)
                };
                if kind == ActorKind::LichDragon {
                    dmg /= 2;
                } else {
                    self.magic.necro.marked.push((id, now + d.mark * mult));
                }
                self.necro_damage(id, dmg * if twice { 2 } else { 1 }, events);
            }
            CorpseExplosion => {
                let source = if let Some(id) = target.filter(|i| self.necro_servant(*i)) {
                    let Some(f) = self.servant(id) else { return };
                    if f.until.is_none() {
                        return;
                    }
                    let kind = f.source;
                    self.disband(id, reverse, events);
                    kind
                } else if let Some(body) = self.necro_body(p, false) {
                    if reverse {
                        self.raise_body(body, d.raise, true, events);
                        return;
                    }
                    let kind = self.origin(body);
                    self.use_body(body);
                    kind
                } else {
                    return;
                };
                if !reverse {
                    self.explode(p, source, critical, twice, events);
                }
            }
            LastService => {
                let Some(id) = target else { return };
                self.magic.necro.service = Some(Service {
                    target: id,
                    critical,
                    reversed: reverse,
                    until: now
                        + if reverse {
                            d.backlash
                        } else {
                            d.service * if twice { 2 } else { 1 }
                        },
                });
                say(events, if reverse { "service_bad" } else { "service" });
            }
            Pallbearers => {
                let Some(at) = self.near_space(p) else { return };
                let cap = d.stones * self.necro_rank().max(3) as u32;
                let cargo = self.necro_pack();
                self.magic.necro.bier = Some(Bier {
                    at,
                    cargo,
                    until: now + d.bier * mult,
                    waiting: false,
                    cap,
                    body: None,
                });
                say(events, "bier");
            }
            _ => unreachable!("not a necromancy spell"),
        }
    }
    fn necro_damage(&mut self, id: ActorId, dmg: i32, events: &mut Vec<Event>) {
        let Some(stats) = self.combat_stats(id) else {
            return;
        };
        let hits = match wound::classify(dmg, stats.threshold) {
            Hurt::None => 0,
            Hurt::Graze(_) | Hurt::Light => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => stats.hits + self.actor(id).extra_hits + self.out_of_tier(id) as u32,
        };
        events.push(Event::Message(
            msg("damage")
                .replace("{name}", self.actor(id).kind.name())
                .replace("{damage}", &dmg.max(0).to_string()),
        ));
        self.hurt_creature(id, hits, events);
    }
    fn grasp(&mut self, id: ActorId, twice: bool, events: &mut Vec<Event>) {
        let d = rules();
        let x = self.actor(id);
        let p = x.pos;
        let Some(stats) = x.kind.stats() else { return };
        let grade = if self.necro_body(p, true).is_some_and(|b| {
            matches!(
                self.structure(b).kind,
                StructureKind::Grave
                    | StructureKind::Coffin
                    | StructureKind::Sarcophagus
                    | StructureKind::PitGrave
            )
        }) || (p.level > 0 && self.zone_at(p) != 0)
        {
            2
        } else if self.necro_body(p, false).is_some() {
            1
        } else {
            0
        };
        let resists = matches!(
            x.kind,
            ActorKind::BarrowLord
                | ActorKind::LichDragon
                | ActorKind::HandOfTheLich
                | ActorKind::HalfHand
        ) && self.play_rng.range(2, 12) + self.necro_rank() as i32 <= stats.might;
        if !stats.traits.spirit && !resists {
            self.magic
                .necro
                .grasp
                .push((id, self.turn() + d.grasp_turns[grade]));
            say(events, "grasp");
        }
        self.necro_damage(
            id,
            d.grasp_damage[grade] * if twice { 2 } else { 1 },
            events,
        );
    }
    fn explode(
        &mut self,
        p: GridPos,
        kind: ActorKind,
        critical: bool,
        twice: bool,
        events: &mut Vec<Event>,
    ) {
        let d = rules();
        let bone = kind.stats().is_some_and(|s| s.bone);
        let rotten = Self::is_the_dead(kind) && !bone;
        let pierce = d.pierce + i32::from(bone);
        let area = self.blast_area(p, d.radius + u32::from(critical));
        self.make_noise(
            p,
            d.noise,
            Sound::BoneCollapse,
            ActorId::PLAYER,
            true,
            events,
        );
        if rotten {
            self.clouds.push(crate::trap::Cloud {
                kind: crate::trap::TrapKind::ChokingGas,
                pos: p,
                until: self.turn() + d.cloud,
                spent: false,
            });
        }
        if self.necro_bier().is_some_and(|q| area.contains(&q)) {
            self.end_bier(true, events);
        }
        if !bone && !rotten {
            self.splash(p, crate::liquids::Liquid::Blood, events);
        }
        for q in area {
            let dmg = d.blast[p.distance(q) as usize] * if twice { 2 } else { 1 };
            if let Some(id) = self.actor_at(q) {
                if id == ActorId::PLAYER {
                    let through = dmg - (self.armour_at(Location::Body) - pierce).max(0);
                    self.hurt_player_with(
                        through,
                        Location::Body,
                        ActorKind::Looter,
                        false,
                        events,
                    );
                } else if let Some(stats) = self.combat_stats(id) {
                    self.necro_damage(id, dmg - (stats.armour - pierce).max(0), events);
                }
            }
            self.shatter_at(q, events);
        }
        say(events, "burst");
    }
    #[cfg(test)]
    pub(crate) fn answer_for_test(&mut self, who: Speaker, option: u8, events: &mut Vec<Event>) {
        if let Speaker::Body(id) = who {
            self.magic.necro.asked.push(id);
        }
        self.has_answered(who, false);
        self.necro_answer(who, option, events);
    }
    fn necro_answer(&mut self, who: Speaker, option: u8, events: &mut Vec<Event>) {
        let at = self.speaker_pos(who);
        let dead = self.dead_of(who);
        if let Some(&question) = Question::ALL.get(option as usize) {
            self.the_dead_answer(who, question, events);
            return;
        }
        let body = match who {
            Speaker::Body(b) => Some(b),
            Speaker::Thing(_) => None,
        };
        let kind = body.map_or(ActorKind::BoneWalker, |b| self.origin(b));
        let answer = match option {
            4 if dead.is_some() => {
                self.has_answered(who, true);
                dead.map_or(String::new(), Dead::tells_who)
            }
            5 if dead.is_some() => dead.map_or("", Dead::tells_burial).to_string(),
            4 => msg("was").replace("{name}", kind.name()),
            5 => {
                if body.is_some_and(|b| self.structure(b).burial.is_some()) {
                    msg("kin")
                } else {
                    msg("alone")
                }
            }
            6 | 10 => {
                let other = self
                    .actors()
                    .filter(|(id, x)| {
                        self.necro_foe(*id)
                            && x.pos.level == at.level
                            && if option == 6 {
                                matches!(
                                    x.kind,
                                    ActorKind::BarrowLord
                                        | ActorKind::Wight
                                        | ActorKind::LichDragon
                                )
                            } else {
                                x.kind == kind
                            }
                    })
                    .min_by_key(|(_, x)| x.pos.distance(at));
                if let Some((_, x)) = other {
                    msg("where")
                        .replace("{name}", x.kind.name())
                        .replace("{dir}", Dir8::toward(at, x.pos).map_or("", Dir8::name))
                        .replace("{range}", &at.distance(x.pos).to_string())
                } else {
                    msg("alone")
                }
            }
            7 if dead.is_some_and(Dead::is_ash) => dead.map_or("", Dead::tells_fear).to_string(),
            7 => {
                let weak = if kind.stats().is_some_and(|s| s.bone) {
                    msg("blunt")
                } else {
                    msg("fire")
                };
                match dead {
                    Some(dead) => format!("{} {weak}", dead.tells_fear()),
                    None => weak,
                }
            }
            8 => {
                self.the_dead_answer(who, Question::WhereIsTheWay, events);
                return;
            }
            9 => {
                self.name_from_the_dead(at, events);
                msg("name")
            }
            _ => {
                let willing = body.filter(|b| {
                    self.room_to_raise()
                        && self.necro_body(at, false) == Some(*b)
                        && self.near_space(at).is_some()
                });
                if let Some(b) = willing {
                    self.raise_body(b, rules().raise, false, events);
                    msg("willing")
                } else {
                    msg("unwilling")
                }
            }
        };
        events.push(Event::Message(format!(
            "{}  {}",
            book().questions[option as usize],
            answer
        )));
    }
    pub(crate) fn grasped(&self, id: ActorId) -> bool {
        self.magic
            .necro
            .grasp
            .iter()
            .any(|&(i, t)| i == id && t > self.turn())
    }
    pub(crate) fn death_marked(&self, id: ActorId) -> bool {
        self.magic
            .necro
            .marked
            .iter()
            .any(|&(i, t)| i == id && t > self.turn())
    }
    pub(crate) fn necro_shrouded(&self, id: ActorId) -> bool {
        let n = &self.magic.necro;
        if self.turn() >= n.shroud || n.noticed.contains(&id) {
            return false;
        }
        let x = self.actor(id);
        Self::is_the_dead(x.kind)
            && x.hits_taken == 0
            && !self.knows_where(id)
            && !matches!(
                x.kind,
                ActorKind::BarrowLord
                    | ActorKind::LichDragon
                    | ActorKind::HandOfTheLich
                    | ActorKind::HalfHand
            )
    }
    pub(crate) fn necro_defence_penalty(&self, id: ActorId) -> i32 {
        if self.grasped(id) {
            rules().defence
        } else {
            0
        }
    }
    pub(crate) fn necro_knell_bonus(&self, id: ActorId) -> i32 {
        if self
            .magic
            .necro
            .furious
            .iter()
            .any(|&(i, t)| i == id && t > self.turn())
        {
            rules().knell_bonus
        } else {
            0
        }
    }
    pub(crate) fn necro_touch(&self, id: ActorId, target: ActorId) -> bool {
        self.death_marked(target) || self.servant(id).is_some_and(|f| f.body.spectral)
    }
    pub(crate) fn marked_defence(&self, target: ActorId) -> i32 {
        if self.death_marked(target) {
            rules().defence
        } else {
            0
        }
    }
    pub(crate) fn strike_blocking_dead(&mut self, enemy: ActorId, events: &mut Vec<Event>) -> bool {
        let p = self.actor(enemy).pos;
        if self.magic.necro.servants.is_empty() || self.actor(enemy).grabbing {
            return false;
        }
        let defender = self
            .magic
            .necro
            .servants
            .iter()
            .find(|f| {
                let x = self.actor(f.id);
                x.alive
                    && x.pos.is_adjacent(p)
                    && (!p.is_adjacent(self.player().pos)
                        || f.order == Order::Guard && x.pos.is_adjacent(self.player().pos))
            })
            .map(|f| f.id);
        if let Some(target) = defender {
            self.bound_strikes(enemy, target, events);
            return true;
        }
        false
    }
    pub(crate) fn servant_treads(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        if !self.necro_servant(id) || !self.actor(id).alive {
            return;
        }
        let Some(t) = self
            .traps
            .iter()
            .position(|t| t.pos == to && t.on.is_none() && !t.reset && t.is_armed())
        else {
            return;
        };
        let kind = self.traps[t].kind;
        self.spring(t, self.player().pos, false, events);
        self.hurt_creature(id, crate::snare::hits_of(kind), events);
    }
    pub(crate) fn servant_strike_description(&self, id: ActorId, foe: ActorId) -> String {
        let key = if self.necro_servant(foe) {
            "intercept"
        } else {
            "strike"
        };
        msg(key)
            .replace("{name}", self.actor(id).kind.name())
            .replace("{foe}", self.actor(foe).kind.name())
    }
    pub(crate) fn necro_gear(&self, id: ActorId, stats: &mut CreatureStats) {
        let Some(f) = self.servant(id) else { return };
        stats.attack += i32::from(f.body.warrior);
        stats.armour += i32::from(f.body.heavy);
        stats.damage += i32::from(f.body.stone) * rules().knell_bonus;
        if f.body.quick {
            stats.pace_x100 = rules().swift;
        }
        if let Some(c) = f.pack {
            let cargo = self.container(c).items();
            for (slot, value) in [
                (EquipSlot::MainHand, &mut stats.damage),
                (EquipSlot::Body, &mut stats.armour),
            ] {
                if cargo
                    .iter()
                    .any(|&(item, _, _)| self.item(item).kind.equip_slots().contains(&slot))
                {
                    *value += 1;
                }
            }
        }
    }
    pub(crate) fn necro_hurt(&mut self, id: ActorId, hits: u32, events: &mut Vec<Event>) {
        if hits == 0 {
            return;
        }
        if self.magic.necro.shroud > self.turn() && !self.magic.necro.noticed.contains(&id) {
            self.magic.necro.noticed.push(id);
        }
        if self.magic.necro.eyes.is_some_and(|e| e.target == Some(id)) {
            self.necro_wake(events);
        }
        if self
            .magic
            .necro
            .service
            .is_some_and(|s| s.target == id && s.reversed && s.until > self.turn())
            && self.combat_stats(id).is_some_and(|s| {
                self.actor(id).hits_taken + hits
                    >= s.hits + self.actor(id).extra_hits + self.out_of_tier(id) as u32
            })
        {
            self.magic.necro.service = None;
            let dmg = self.player().character.wound_threshold() + 1;
            self.hurt_player_with(dmg, Location::Body, ActorKind::Looter, false, events);
            say(events, "reflected");
        }
    }
    pub(crate) fn last_service(&mut self, hurt: Hurt, events: &mut Vec<Event>) -> bool {
        let Some(s) = self.magic.necro.service else {
            return false;
        };
        let f = self.actor(s.target);
        if s.reversed
            || s.until <= self.turn()
            || !f.alive
            || !near(f.pos, self.player().pos, rules().service_range)
        {
            return false;
        }
        if !matches!(hurt, Hurt::Serious | Hurt::Mortal)
            && !(hurt == Hurt::Light && self.player().health.wound_points() + 1 >= wound::DOWN_AT)
        {
            return false;
        }
        self.disband(s.target, false, events);
        let player = self.player_mut();
        player.stamina = (player.stamina + rules().recovery).min(player.stamina_max());
        if s.critical {
            if let Some(i) = player
                .health
                .wounds
                .iter()
                .position(|w| w.severity == Severity::Light)
            {
                self.remove_wound(i);
            }
        }
        say(events, "sacrifice");
        true
    }

    fn raise_body(&mut self, b: StructureId, turns: u64, hostile: bool, events: &mut Vec<Event>) {
        let Some(p) = self.near_space(self.structure(b).pos) else {
            return;
        };
        let source = self.origin(b);
        let kind = match source {
            ActorKind::CryptSpider
            | ActorKind::GraveBeetle
            | ActorKind::RisenLooter
            | ActorKind::BoneWalker => source,
            _ if source.stats().is_some_and(|s| s.bone) => ActorKind::BoneWalker,
            _ => ActorKind::Shambler,
        };
        let Some(id) = self.spawn_actor(kind, p) else {
            return;
        };
        let loose = self.structure(b).kind == StructureKind::Dressing(Dressing::Bones);
        self.use_body(b);
        self.actor_mut(id).revealed = true;
        self.actor_mut(id).mind.state = State::Idle;
        if loose {
            self.actor_mut(id).hits_taken = kind.stats().unwrap().hits.saturating_sub(1);
        }
        if hostile {
            self.start_hunting(id, false, events);
            say(events, "hostile");
            return;
        }
        self.magic.necro.servants.push(Servant {
            id,
            until: Some(self.turn() + turns),
            order: Order::Follow,
            source,
            body: Body::default(),
            pack: None,
        });
        say(events, "raise");
    }
    fn build_companion(
        &mut self,
        body: Body,
        hits: u32,
        extra: u32,
        hostile: bool,
        events: &mut Vec<Event>,
    ) {
        let Some(id) = self
            .near_space(self.player().pos)
            .and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p))
        else {
            self.magic.necro.travelling = Some((body, hits, extra));
            return;
        };
        let name = book().names[self.magic.necro.name].clone();
        let a = self.actor_mut(id);
        a.name = name.clone();
        a.extra_hits = extra;
        a.hits_taken = hits;
        a.revealed = true;
        a.mind.state = State::Idle;
        self.magic.necro.rebuild = false;
        if hostile {
            self.start_hunting(id, false, events);
            say(events, "hostile");
            return;
        }
        let pack = self
            .magic
            .necro
            .travelling_pack
            .take()
            .or_else(|| Some(self.necro_pack()));
        self.magic.necro.servants.push(Servant {
            id,
            until: None,
            source: ActorKind::BoneWalker,
            order: Order::Follow,
            body,
            pack,
        });
        events.push(Event::Message(msg("built").replace("{name}", &name)));
    }
    fn disband(&mut self, id: ActorId, hostile: bool, events: &mut Vec<Event>) {
        let Some(i) = self.magic.necro.servants.iter().position(|f| f.id == id) else {
            return;
        };
        let f = self.magic.necro.servants.remove(i);
        let p = self.actor(id).pos;
        if self.magic.necro.service.is_some_and(|s| s.target == id) {
            self.magic.necro.service = None;
        }
        if self.magic.necro.eyes.is_some_and(|e| e.target == Some(id)) {
            self.necro_wake(events);
        }
        if let Some(pack) = f.pack {
            self.drop_cargo(pack, p);
        }
        if hostile {
            self.start_hunting(id, false, events);
            say(events, "hostile");
            return;
        }
        self.actor_mut(id).alive = false;
        if f.until.is_none() {
            self.magic.necro.parts.heart += 1;
            self.magic.necro.rebuild = true;
            say(events, "heart");
        } else {
            say(events, "fall");
        }
    }
    pub(crate) fn necro_bump(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        if !self.necro_servant(id) {
            return false;
        }
        self.swap_places(id, events);
        true
    }
    fn send_order(&mut self, id: ActorId, order: Order) {
        if let Some(f) = self.magic.necro.servants.iter_mut().find(|f| f.id == id) {
            f.order = order;
        }
    }
    pub(crate) fn necro_actor_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let servant = self.servant(id)?;
        let order = servant.order;
        let swift = servant.body.quick;
        if servant.until.is_some_and(|end| end <= self.turn()) {
            self.disband(id, false, events);
            return Some(cost::WAIT);
        }
        if self.magic.necro.eyes.is_some_and(|e| e.target == Some(id)) {
            return Some(cost::WAIT);
        }
        let p = self.actor(id).pos;
        let here = self.player().pos;
        self.actor_mut(id).mind.state = State::Idle;
        let target = match order {
            Order::Attack(foe) if self.necro_foe(foe) && self.actor(foe).pos.level == p.level => {
                Some(foe)
            }
            Order::Retreat | Order::Scout(_) => None,
            _ => self
                .actors()
                .filter(|(i, x)| {
                    self.necro_foe(*i)
                        && near(x.pos, p, rules().hunt)
                        && (x.mind.state == State::Hunting || self.death_marked(*i))
                        && (x.pos.is_adjacent(p)
                            || order == Order::Guard && near(x.pos, here, rules().hunt)
                            || self.death_marked(*i))
                })
                .min_by_key(|(i, x)| (!self.death_marked(*i), x.pos.distance(p), i.0))
                .map(|(i, _)| i),
        };
        if let Some(foe) = target {
            let goal = self.actor(foe).pos;
            if p.is_adjacent(goal) {
                self.bound_strikes(id, foe, events);
                return Some(cost::STEP);
            }
            if order != Order::Hold {
                return Some(self.servant_step(id, goal, swift, events));
            }
        }
        let goal = match order {
            Order::Hold => return Some(cost::WAIT),
            Order::Scout(q) if p != q => q,
            Order::Scout(_) => {
                self.send_order(id, Order::Hold);
                return Some(cost::WAIT);
            }
            _ => {
                if matches!(order, Order::Attack(_))
                    || order == Order::Retreat && p.is_adjacent(here)
                {
                    self.send_order(id, Order::Follow);
                }
                if near(
                    p,
                    here,
                    if order == Order::Follow {
                        rules().follow
                    } else {
                        1
                    },
                ) {
                    return Some(cost::WAIT);
                }
                here
            }
        };
        Some(self.servant_step(id, goal, swift, events))
    }
    fn servant_step(
        &mut self,
        id: ActorId,
        goal: GridPos,
        swift: bool,
        events: &mut Vec<Event>,
    ) -> u32 {
        let before = self.actor(id).pos;
        let paid = self.step_toward(id, goal, events).unwrap_or(cost::WAIT);
        if swift && self.actor(id).pos != before {
            rules().swift
        } else {
            paid
        }
    }
    pub fn necro_timers(&self) -> Vec<(Spell, u64)> {
        let n = &self.magic.necro;
        let mut timers = vec![(Spell::ShroudOfTheDead, n.shroud)];
        if let Some(b) = &n.bier {
            timers.push((Spell::Pallbearers, b.until));
        }
        if let Some(s) = n.service {
            timers.push((Spell::LastService, s.until));
        }
        if let Some(e) = n.eyes {
            timers.push((Spell::BorrowedEyes, e.until));
        }
        timers.extend(
            n.servants
                .iter()
                .filter_map(|f| f.until.map(|t| (Spell::RaiseDead, t))),
        );
        timers.retain(|(_, t)| *t > self.turn());
        timers
    }
    pub fn necro_focus(&self) -> Option<GridPos> {
        let e = self.magic.necro.eyes?;
        let p = match e.target {
            Some(id) if self.actor(id).alive => self.actor(id).pos,
            Some(_) => return None,
            None => e.at,
        };
        (e.until > self.turn() && near(self.player().pos, p, e.reach)).then_some(p)
    }
    pub(crate) fn necro_wake(&mut self, events: &mut Vec<Event>) {
        if self.magic.necro.eyes.take().is_some() {
            say(events, "wake");
        }
    }
    pub(crate) fn necro_sight(&self, visible: &mut [bool]) {
        let level = self.current_level();
        if self.magic.necro.blind > self.turn() {
            let p = self.player().pos;
            visible.fill(false);
            visible[(p.y * level.width + p.x) as usize] = true;
        }
        if let Some(p) = self.necro_focus() {
            crate::fov::field_of_view(
                (p.x, p.y),
                rules().sight,
                |x, y| self.blocks_sight(GridPos::new(p.level, x, y)),
                |x, y| {
                    if level.cell(x, y).is_some() {
                        visible[(y * level.width + x) as usize] = true;
                    }
                },
            );
        }
    }
    pub(crate) fn necro_action(&mut self, a: Action, events: &mut Vec<Event>) -> Option<u32> {
        use Action::*;
        let Some(e) = self.magic.necro.eyes else {
            if self.grasped(ActorId::PLAYER)
                && matches!(
                    a,
                    Move(_) | Run(_) | Sneak(_) | StepBack(_) | Travel(..) | TakeWay(_)
                )
            {
                say(events, "bound");
                return Some(cost::FREE);
            }
            return None;
        };
        match a {
            Undead(Command::EndEyes) | Stop => {
                self.necro_wake(events);
                Some(cost::FREE)
            }
            Wait => Some(cost::WAIT),
            Move(d) | Run(d) | Sneak(d) | StepBack(d) if e.target.is_some() => {
                let id = e.target?;
                let (x, y) = d.delta();
                let p = self.actor(id).pos.offset(x, y);
                if !near(p, self.player().pos, e.reach) {
                    self.necro_wake(events);
                    return Some(cost::FREE);
                }
                if let Some(foe) = self.actor_at(p).filter(|&i| self.necro_foe(i)) {
                    self.bound_strikes(id, foe, events);
                    return Some(cost::STEP);
                }
                if self.creature_can_enter(p) {
                    self.move_creature(id, p, events);
                    return Some(cost::STEP);
                }
                if let Some(door) = self.door_to_open(p).filter(|&b| !self.structure(b).spiked) {
                    self.structures[door.0 as usize].state = OpenState::Open;
                    self.make_noise(
                        p,
                        crate::noise::loud::DOOR,
                        Sound::DoorOpen,
                        id,
                        true,
                        events,
                    );
                    return Some(cost::OPEN_CLOSE);
                }
                Some(cost::FREE)
            }
            _ => {
                say(events, "still");
                Some(cost::FREE)
            }
        }
    }
    fn necro_pack(&mut self) -> ContainerId {
        let side = rules().cargo_size;
        self.new_container(Some((side, side))).expect("bearer pack")
    }
    fn cargo(&self, id: Option<ActorId>) -> Option<(GridPos, ContainerId, u32)> {
        if let Some(i) = id {
            let c = self.servant(i)?.pack?;
            Some((self.actor(i).pos, c, rules().pack_stones))
        } else {
            let b = self.magic.necro.bier.as_ref()?;
            Some((b.at, b.cargo, b.cap))
        }
    }
    pub(crate) fn drop_cargo(&mut self, c: ContainerId, p: GridPos) {
        for (i, _, _) in self.container(c).items() {
            self.detach(i);
            self.reattach(i, ItemLocation::Ground(p), None);
        }
    }
    fn cargo_weight(&self, c: ContainerId) -> u32 {
        self.container(c)
            .items()
            .into_iter()
            .map(|(i, _, _)| self.loaded_weight(i))
            .sum()
    }
    fn end_bier(&mut self, violent: bool, events: &mut Vec<Event>) {
        if let Some(b) = self.magic.necro.bier.take() {
            self.drop_cargo(b.cargo, b.at);
            if let Some(id) = b.body {
                self.land_body(id, b.at);
            }
            if violent {
                self.shatter_at(b.at, events);
            }
            say(events, "land");
        }
    }
    fn land_body(&mut self, b: StructureId, p: GridPos) {
        let s = &mut self.structures[b.0 as usize];
        let old = s.pos;
        s.gone = false;
        s.pos = p;
        if let Some(c) = self.levels[old.level].cell_mut(old.x, old.y) {
            c.structures.retain(|i| *i != b);
        }
        if let Some(c) = self.levels[p.level].cell_mut(p.x, p.y) {
            c.structures.push(b);
        }
    }
    fn necro_warning(&self, remaining: u64, key: &str, events: &mut Vec<Event>) {
        if rules().warnings.contains(&remaining) {
            events.push(Event::Message(
                msg(key).replace("{turns}", &remaining.to_string()),
            ));
        }
    }
    pub(crate) fn necro_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        let here = self.player().pos;
        let n = &mut self.magic.necro;
        n.grasp.retain(|&(_, t)| t > now);
        n.marked.retain(|&(_, t)| t > now);
        n.furious.retain(|&(_, t)| t > now);
        if n.service.is_some_and(|s| s.until <= now) {
            n.service = None;
            say(events, "unbound");
        }
        if n.shroud != 0 && n.shroud <= now {
            n.shroud = 0;
            n.noticed.clear();
            say(events, "fade");
        }
        let previous = n.previous.unwrap_or(here);
        // A position is only needed to follow a real level transition.
        n.previous = (!n.servants.is_empty() || n.bier.is_some()).then_some(here);
        if n.eyes.is_some() && self.necro_focus().is_none() {
            self.necro_wake(events);
        }
        for i in (0..self.magic.necro.servants.len()).rev() {
            let f = &self.magic.necro.servants[i];
            let id = f.id;
            let x = self.actor(id);
            if !x.alive || f.until.is_some_and(|t| t <= now) {
                self.disband(id, false, events);
                continue;
            }
            if let Some(t) = f.until {
                self.necro_warning(t - now, "ending", events);
            }
            if previous.level != here.level
                && near(x.pos, previous, rules().hunt)
                && !matches!(f.order, Order::Hold | Order::Scout(_))
            {
                if let Some(at) = self.near_space(here) {
                    let time = self.time();
                    let a = self.actor_mut(id);
                    a.pos = at;
                    a.parked = false;
                    a.next_time = time;
                }
            }
        }
        if let Some((frame, hits, extra)) = self.magic.necro.travelling.take() {
            self.build_companion(frame, hits, extra, false, events);
        }
        let Some(b) = self.magic.necro.bier.as_ref() else {
            return;
        };
        if b.until <= now || self.at_camp() {
            self.end_bier(false, events);
            return;
        }
        self.necro_warning(b.until - now, "bearers", events);
        if b.waiting || b.at.is_adjacent(here) {
            return;
        }
        let from = b.at;
        let to = if from.level == here.level {
            crate::path::first_step((from.x, from.y), (here.x, here.y), 256, |x, y| {
                self.is_passable(GridPos::new(from.level, x, y))
            })
            .map(|(x, y)| GridPos::new(from.level, x, y))
        } else if near(previous, from, rules().hunt) {
            self.near_space(here)
        } else {
            None
        };
        if let Some(q) = to {
            self.magic.necro.bier.as_mut().unwrap().at = q;
            self.make_noise(
                q,
                crate::noise::loud::WALK,
                Sound::BoneRattle,
                ActorId::PLAYER,
                true,
                events,
            );
        }
    }
    pub(crate) fn necro_depart(&mut self) -> Necro {
        let mut events = vec![];
        self.end_bier(false, &mut events);
        for f in std::mem::take(&mut self.magic.necro.servants) {
            let x = self.actor(f.id);
            if f.until.is_none() && x.alive {
                self.magic.necro.travelling = Some((f.body, x.hits_taken, x.extra_hits));
                self.magic.necro.travelling_pack = f.pack;
            } else if let Some(c) = f.pack {
                self.drop_cargo(c, self.actor(f.id).pos);
            }
            self.actor_mut(f.id).alive = false;
        }
        let n = &mut self.magic.necro;
        let local = Necro {
            skulls: std::mem::take(&mut n.skulls),
            origins: std::mem::take(&mut n.origins),
            spent: std::mem::take(&mut n.spent),
            asked: std::mem::take(&mut n.asked),
            ..Default::default()
        };
        let mut travelling = std::mem::replace(n, local);
        travelling.eyes = None;
        travelling.service = None;
        travelling.shroud = 0;
        travelling.noticed.clear();
        travelling.grasp.clear();
        travelling.marked.clear();
        travelling.furious.clear();
        travelling.previous = None;
        travelling
    }
    pub(crate) fn necro_arrive(&mut self, previous: Necro) {
        let here = self.player().pos;
        let n = &mut self.magic.necro;
        n.previous = n.travelling.is_some().then_some(here);
        n.skulls = previous.skulls;
        n.origins = previous.origins;
        n.spent = previous.spent;
        n.asked = previous.asked;
        if let Some((body, hits, extra)) = n.travelling.take() {
            self.build_companion(body, hits, extra, false, &mut vec![]);
        }
    }

    fn harvest(&mut self, p: GridPos, events: &mut Vec<Event>) -> bool {
        if !self.player().pos.is_adjacent(p)
            || self.carried_count(ItemKind::Knife) + self.carried_count(ItemKind::Dagger) == 0
        {
            return false;
        }
        let jar = self.current_level().cell(p.x, p.y).and_then(|c| {
            c.structures.iter().copied().find(|&id| {
                let x = self.structure(id);
                !x.hidden && !x.gone && x.kind == StructureKind::Dressing(Dressing::OrganJars)
            })
        });
        if let Some(b) = jar {
            self.magic.necro.parts.heart += 1;
            self.use_body(b);
        } else if let Some(b) = self.necro_body(p, false) {
            let kind = self.origin(b);
            let d = rules();
            let expert = self
                .player()
                .character
                .skill(Skill::Healing)
                .max(self.necro_rank())
                >= d.harvest_rating;
            let loose = self.structure(b).kind == StructureKind::Dressing(Dressing::Bones);
            let parts = &mut self.magic.necro.parts;
            parts.skull += 1;
            parts.arms += 2;
            if !loose {
                parts.torso += 1;
                parts.legs += 2;
                if !kind.stats().is_some_and(|s| s.bone || s.traits.stone)
                    && (expert || !Self::is_the_dead(kind))
                {
                    parts.heart += 1;
                }
                if expert {
                    match kind {
                        ActorKind::StoneWarden => parts.stone += 1,
                        ActorKind::Wight | ActorKind::BarrowLord => parts.spectral += 1,
                        ActorKind::BoneWalker
                        | ActorKind::RisenLooter
                        | ActorKind::MaskedDead
                        | ActorKind::BarrowBowman
                        | ActorKind::Oathman => parts.warrior += 1,
                        ActorKind::Shambler
                        | ActorKind::BogDead
                        | ActorKind::BoneHeap
                        | ActorKind::CairnWalker => parts.heavy += 1,
                        ActorKind::CryptSpider | ActorKind::Ghoul => parts.quick += 1,
                        _ => (),
                    }
                }
            } else {
                parts.bundles += 1;
            }
            self.use_body(b);
        } else {
            return false;
        }
        events.push(Event::Message(self.magic.necro.parts.describe()));
        true
    }
    fn bearer_items(&self, at: GridPos) -> Vec<ItemId> {
        let mut items = vec![];
        for p in [self.player().pos, at] {
            if let Some(c) = self.levels[p.level].cell(p.x, p.y) {
                items.extend(c.items.iter().copied());
            }
            if p == at {
                break;
            }
        }
        items
    }
    fn bearer_rows(&self, id: Option<ActorId>, rows: &mut Vec<RiteRow>) {
        let Some((p, c, cap)) = self.cargo(id) else {
            return;
        };
        let weight = self.cargo_weight(c);
        let suffix = msg(if id.is_some() { "pack" } else { "load" });
        let note = msg("capacity")
            .replace("{load}", &format!("{}.{}", weight / 10, weight % 10))
            .replace("{max}", &cap.to_string());
        let near = p.is_adjacent(self.player().pos);
        rows.push(RiteRow {
            label: format!("{suffix} • {}", msg("empty")),
            price: String::new(),
            note: note.clone(),
            live: near,
            act: Action::Undead(Command::Unload(id)),
        });
        if near {
            for i in self.bearer_items(p) {
                rows.push(RiteRow {
                    label: format!("{suffix} • {}", self.item(i).display_name()),
                    price: String::new(),
                    note: note.clone(),
                    live: weight + self.loaded_weight(i) <= cap * 10,
                    act: Action::Undead(Command::Load(id, i)),
                });
            }
        }
    }
    pub fn undead_rows(&self) -> Vec<RiteRow> {
        let mut rows = vec![];
        let here = self.player().pos;
        let n = &self.magic.necro;
        let parts = &n.parts;
        let d = rules();
        let mut row = |cmd: Command, key: &str, note: String, live: bool, turns: u32| {
            rows.push(RiteRow {
                act: Action::Undead(cmd),
                label: msg(key),
                note,
                live,
                price: if turns == 0 {
                    String::new()
                } else {
                    msg("time").replace("{n}", &turns.to_string())
                },
            });
        };
        use Command::*;
        if n.eyes.is_some() {
            row(EndEyes, "end", msg("eyes"), true, 0);
            return rows;
        }
        if self.knows_spell(Spell::RaiseDead)
            || self.knows_spell(Spell::AssembleUndead)
            || self.knows_spell(Spell::BorrowedEyes)
            || self.carried_items().iter().any(|&id| {
                self.item(id)
                    .scroll_spell()
                    .is_some_and(|s| s.def().school == School::Necromancy)
            })
            || parts.skull > 0
            || parts.bundles > 0
            || n.prepared.is_some()
        {
            row(Harvest(here), "harvest", msg("knife"), true, d.harvest);
            if parts.bundles > 0 {
                row(SetBones(here), "bones", msg("place"), true, 1);
            }
            if parts.skull > parts.warrior {
                row(SetSkull(here), "set", msg("place"), true, 1);
            }
            if n.skulls.iter().any(|p| p.is_adjacent(here)) {
                row(TakeSkull(here), "take", msg("place"), true, 1);
            }
            if self.companion().is_none() {
                row(Name, "name_body", book().names[n.name].clone(), true, 0);
                if n.prepared.is_none() {
                    row(
                        Cycle,
                        "cycle",
                        msg(["best", "plain", "spectral"][n.preference as usize]),
                        true,
                        0,
                    );
                    row(
                        Prepare,
                        "prepare",
                        parts.describe(),
                        parts.ready(),
                        d.prepare,
                    );
                } else {
                    row(Prepare, "ready", msg("bind"), false, 0);
                }
            }
        }
        if let Some(b) = &n.bier {
            row(
                WaitBier,
                if b.waiting { "follow" } else { "wait" },
                msg("bier"),
                true,
                1,
            );
            row(Recall, "recall", msg("bier"), true, 1);
            row(Carry(here), "carry", msg("remains"), true, 1);
            row(DropBier, "dismiss", msg("land"), true, 1);
        }
        if let Some(id) = self.companion() {
            row(
                Repair,
                "repair",
                msg("mend"),
                parts.arms > 0
                    && self.actor(id).pos.is_adjacent(here)
                    && self.actor(id).hits_taken > 0,
                d.repair,
            );
        }
        for f in &n.servants {
            let x = self.actor(f.id);
            let name = if x.name.is_empty() {
                x.kind.name()
            } else {
                &x.name
            };
            let desc = if let Some(t) = f.until {
                msg("time").replace("{n}", &t.saturating_sub(self.turn()).to_string())
            } else {
                msg("forever")
            };
            let note = format!("{} • {}  ({}, {})", name, desc, x.pos.x, x.pos.y);
            for (cmd, key) in [
                (Order(f.id, crate::necro::Order::Follow), "follow"),
                (Order(f.id, crate::necro::Order::Hold), "hold"),
                (Order(f.id, crate::necro::Order::Guard), "guard"),
                (Order(f.id, crate::necro::Order::Retreat), "retreat"),
                (Order(f.id, crate::necro::Order::Scout(here)), "scout"),
                (Strike(f.id, here), "attack"),
            ] {
                row(cmd, key, note.clone(), x.pos.level == here.level, 1);
            }
        }
        self.bearer_rows(None, &mut rows);
        if let Some(id) = self.companion() {
            self.bearer_rows(Some(id), &mut rows);
        }
        rows
    }
    pub(crate) fn resolve_undead(&mut self, cmd: Command, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let d = rules();
        if let Command::Harvest(p) = cmd {
            if self.harvest(p, events) {
                return d.harvest * cost::WAIT;
            }
        }
        let n = &self.magic.necro;
        match cmd {
            Command::SetBones(p)
                if n.parts.bundles > 0 && here.is_adjacent(p) && self.is_passable(p) =>
            {
                self.spawn_structure(StructureKind::Remains, p);
                self.magic.necro.parts.bundles -= 1;
            }
            Command::SetSkull(p)
                if n.parts.skull > n.parts.warrior
                    && here.is_adjacent(p)
                    && self.is_passable(p)
                    && !self.necro_skull(p) =>
            {
                self.magic.necro.skulls.push(p);
                self.magic.necro.parts.skull -= 1;
                say(events, "placed");
            }
            Command::TakeSkull(p) if here.is_adjacent(p) && self.necro_skull(p) => {
                self.magic.necro.skulls.retain(|q| *q != p);
                self.magic.necro.parts.skull += 1;
            }
            Command::Name if self.companion().is_none() => {
                self.magic.necro.name = (n.name + 1) % book().names.len();
                events.push(Event::Message(book().names[self.magic.necro.name].clone()));
                return cost::FREE;
            }
            Command::Cycle if self.companion().is_none() && n.prepared.is_none() => {
                self.magic.necro.preference = (n.preference + 1) % 3;
                return cost::FREE;
            }
            Command::Prepare
                if self.companion().is_none() && n.prepared.is_none() && n.parts.ready() =>
            {
                let n = &mut self.magic.necro;
                n.prepared = Some(n.parts.take(n.preference));
                say(events, "bind");
                return d.prepare * cost::WAIT;
            }
            Command::Repair
                if n.parts.arms > 0
                    && self.companion().is_some_and(|id| {
                        self.actor(id).pos.is_adjacent(here) && self.actor(id).hits_taken > 0
                    }) =>
            {
                let id = self.companion().unwrap();
                self.actor_mut(id).hits_taken =
                    self.actor(id).hits_taken.saturating_sub(d.repair_hits);
                let parts = &mut self.magic.necro.parts;
                parts.arms -= 1;
                parts.stone = parts.stone.min(parts.arms);
                parts.spectral = parts.spectral.min(parts.arms - parts.stone);
                say(events, "mended");
                return d.repair * cost::WAIT;
            }
            Command::EndEyes => {
                self.necro_wake(events);
                return cost::FREE;
            }
            Command::Order(id, order)
                if self.necro_servant(id)
                    && self.actor(id).pos.level == here.level
                    && match order {
                        Order::Attack(_) => false,
                        Order::Scout(q) => self.is_visible(q) && self.is_passable(q),
                        _ => true,
                    } =>
            {
                self.send_order(id, order)
            }
            Command::Strike(id, q)
                if self.necro_servant(id)
                    && self.actor(id).pos.level == here.level
                    && self.is_visible(q)
                    && self.actor_at(q).is_some_and(|i| self.necro_foe(i)) =>
            {
                self.send_order(id, Order::Attack(self.actor_at(q).unwrap()))
            }
            Command::WaitBier if n.bier.is_some() => {
                let b = self.magic.necro.bier.as_mut().unwrap();
                b.waiting = !b.waiting;
            }
            Command::Recall if n.bier.is_some() => {
                self.magic.necro.bier.as_mut().unwrap().waiting = false;
            }
            Command::DropBier if n.bier.is_some() => self.end_bier(false, events),
            Command::Carry(p)
                if n.bier.as_ref().is_some_and(|b| {
                    b.body.is_none() && b.at.is_adjacent(p) && here.is_adjacent(p)
                }) && self.necro_body(p, false).is_some_and(|b| {
                    matches!(
                        self.structure(b).kind,
                        StructureKind::Remains | StructureKind::DeadLooter
                    )
                }) =>
            {
                let b = self.necro_body(p, false).unwrap();
                self.structures[b.0 as usize].gone = true;
                self.magic.necro.bier.as_mut().unwrap().body = Some(b);
            }
            Command::Load(id, i) => {
                if let Some((p, c, cap)) = self.cargo(id) {
                    if here.is_adjacent(p)
                        && self.bearer_items(p).contains(&i)
                        && self.cargo_weight(c) + self.loaded_weight(i) <= cap * 10
                        && self.move_to_container(i, c, None)
                    {
                        return cost::WAIT;
                    }
                }
                say(events, "invalid");
                return cost::FREE;
            }
            Command::Unload(id) if self.cargo(id).is_some_and(|(p, _, _)| here.is_adjacent(p)) => {
                let (p, c, _) = self.cargo(id).unwrap();
                self.drop_cargo(c, p);
                if id.is_none() {
                    if let Some(b) = self.magic.necro.bier.as_mut().unwrap().body.take() {
                        self.land_body(b, p);
                    }
                }
            }
            _ => {
                say(events, "invalid");
                return cost::FREE;
            }
        }
        cost::WAIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        background::Background,
        liquids::Liquid,
        region::{move_field, MemoryShelf},
    };

    fn room() -> World {
        let mut w = World::from_rows(
            &[
                "#################",
                "#...............#",
                "#.@.............#",
                "#...............#",
                "#...............#",
                "#################",
            ],
            Background::Necromancer,
            9,
        );
        w.no_wandering = true;
        w.sorcery.light_until = 10_000;
        w.refresh_sight();
        w
    }
    fn cast(w: &mut World, s: Spell, p: GridPos, power: Power) {
        let aim = Aim::new(p);
        w.necro_valid(s, aim).unwrap();
        w.necro_cast(s, aim, power, &mut vec![]);
    }
    fn summon(w: &mut World, p: GridPos) -> ActorId {
        w.spawn_structure(StructureKind::Remains, p);
        cast(w, Spell::RaiseDead, p, Power::Normal);
        w.actor_at(p).unwrap()
    }
    fn tick(w: &mut World, turns: u64) -> Vec<Event> {
        w.time += turns * crate::schedule::TURN;
        let mut e = vec![];
        w.necro_turn(&mut e);
        e
    }
    #[test]
    fn a_body_without_goods_can_be_raised_and_does_not_replace_later_loot() {
        let mut w = room();
        let p = w.player().pos.offset(1, 0);
        let ghoul = w.spawn_actor(ActorKind::Ghoul, p).unwrap();
        w.hurt_creature(ghoul, 100, &mut vec![]);
        let body = w.necro_body(p, false).unwrap();
        assert_eq!(w.origin(body), ActorKind::Ghoul);
        assert!(w.structure(body).container.is_none());
        assert!(!w
            .interactions_at(p)
            .iter()
            .any(|(_, action)| { *action == crate::world::Interaction::Rummage }));

        let walker = w.spawn_actor(ActorKind::BoneWalker, p).unwrap();
        w.hurt_creature(walker, 100, &mut vec![]);
        let loot = w.necro_body(p, false).unwrap();
        assert_ne!(loot, body);
        assert_eq!(w.origin(loot), ActorKind::BoneWalker);
        assert!(w.structure(loot).container.is_some());
        w.use_body(loot);
        assert_eq!(w.necro_body(p, false), Some(body));
        cast(&mut w, Spell::RaiseDead, p, Power::Normal);
        assert!(w.necro_servant(w.actor_at(p).unwrap()));
    }

    #[test]
    fn starter_bones_serve_once_for_five_hundred_turns() {
        let mut w = room();
        let p = w.player().pos.offset(1, 0);
        assert!(w.knows_spell(Spell::RaiseDead) && w.knows_spell(Spell::BorrowedEyes));
        assert!(w
            .undead_rows()
            .iter()
            .any(|r| matches!(r.act, Action::Undead(Command::SetBones(_)))));
        w.perform(Action::Undead(Command::SetBones(p)));
        let b = w.necro_body(p, false).unwrap();
        let ring = w
            .spawn_item(
                ItemKind::Ring,
                ItemLocation::Container(w.structure(b).container.unwrap()),
            )
            .unwrap();
        cast(&mut w, Spell::RaiseDead, p, Power::Normal);
        let id = w.actor_at(p).unwrap();
        assert!(w.necro_servant(id));
        assert!(w.necro_valid(Spell::RaiseDead, Aim::new(p)).is_err());
        assert_eq!(w.item(ring).location, ItemLocation::Ground(p));
        assert_eq!(w.necro_timers(), vec![(Spell::RaiseDead, w.turn() + 500)]);
        for delta in [400, 70, 20] {
            assert!(!tick(&mut w, delta).is_empty());
        }
        assert!(w.actor(id).alive);
        tick(&mut w, 10);
        assert!(!w.actor(id).alive && !w.necro_servant(id));
        assert!(w.necro_body(p, false).is_none());
    }
    #[test]
    fn a_guard_yields_to_the_player_but_intercepts_an_enemy_and_trips_a_floor_trap() {
        let mut w = room();
        let p = w.player().pos;
        let q = p.offset(1, 0);
        let id = summon(&mut w, q);
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, q);
        assert_eq!(w.actor(id).pos, p);
        assert!(events.iter().all(|e| !matches!(e, Event::Attack(_))));
        w.start_hunting(id, false, &mut vec![]);
        assert_ne!(w.actor(id).mind.state, State::Hunting);
        w.send_order(id, Order::Guard);
        let enemy = w.spawn_actor(ActorKind::Shambler, p.offset(0, -1)).unwrap();
        let mut events = vec![];
        assert!(w.strike_blocking_dead(enemy, &mut events));
        assert!(events.iter().any(|e| matches!(e, Event::Attack(_))));
        let mut w = room();
        let id = summon(&mut w, q);
        let to = q.offset(1, 0);
        let trap = w.add_trap(crate::trap::TrapKind::Darts, to, 1);
        w.move_creature(id, to, &mut vec![]);
        assert!(w.traps[trap].found && w.traps[trap].sprung);
        assert!(w.actor(id).hits_taken > 0);
    }
    #[test]
    fn cap_traps_movement_and_reversals() {
        let mut w = room();
        let p = w.player().pos;
        let a = summon(&mut w, p.offset(1, 0));
        summon(&mut w, p.offset(-1, 0));
        let q = p.offset(0, 1);
        w.spawn_structure(StructureKind::Dressing(Dressing::Bones), q);
        assert!(w.necro_valid(Spell::RaiseDead, Aim::new(q)).is_err());
        cast(
            &mut w,
            Spell::CorpseExplosion,
            p.offset(1, 0),
            Power::Reversed,
        );
        assert!(!w.necro_servant(a) && w.actor(a).alive);
        assert_eq!(w.actor(a).mind.state, State::Hunting);
        cast(&mut w, Spell::RaiseDead, q, Power::Critical);
        let f = w.actor_at(q).unwrap();
        assert!(w.necro_servant(f));
        assert_eq!(w.servant(f).unwrap().until, Some(w.turn() + 750));
        cast(
            &mut w,
            Spell::GraspOfTheGrave,
            p.offset(1, 0),
            Power::Reversed,
        );
        assert_eq!(
            w.necro_action(Action::Move(Dir8::N), &mut vec![]),
            Some(cost::FREE)
        );
        tick(&mut w, 3);
        assert_eq!(w.necro_action(Action::Move(Dir8::N), &mut vec![]), None);
    }
    #[test]
    fn shroud_grasp_and_knell_distinguish_the_living_dead_and_stone() {
        let mut w = room();
        let p = w.player().pos;
        let q = p.offset(3, 0);
        let dead = w.spawn_actor(ActorKind::Shambler, q).unwrap();
        let vermin = w.spawn_actor(ActorKind::RatPack, p.offset(3, -1)).unwrap();
        let stone = w
            .spawn_actor(ActorKind::StoneWarden, p.offset(4, 0))
            .unwrap();
        cast(&mut w, Spell::ShroudOfTheDead, p, Power::Critical);
        assert!(w.shrouded_from(dead) && !w.shrouded_from(vermin));
        assert_eq!(
            w.necro_timers(),
            vec![(Spell::ShroudOfTheDead, w.turn() + 120)]
        );
        let before = w.combat_stats(dead).unwrap().defence;
        cast(&mut w, Spell::GraspOfTheGrave, q, Power::Normal);
        assert!(w.actor(dead).hits_taken > 0 && !w.necro_shrouded(dead));
        assert_eq!(w.combat_stats(dead).unwrap().defence, before - 2);
        w.move_creature(dead, q.offset(-1, 0), &mut vec![]);
        assert_eq!(w.actor(dead).pos, q);
        tick(&mut w, 3);
        assert!(!w.grasped(dead));
        cast(&mut w, Spell::DeathKnell, q, Power::Normal);
        assert!(w.death_marked(dead));
        cast(&mut w, Spell::DeathKnell, p.offset(4, 0), Power::Critical);
        assert!(!w.death_marked(stone) && w.actor(stone).hits_taken == 0);
        tick(&mut w, 6);
        assert!(!w.death_marked(dead));
    }
    #[test]
    fn a_body_can_answer_once_and_become_a_named_companion() {
        let mut w = room();
        let p = w.player().pos;
        let q = p.offset(1, 0);
        let b = w.spawn_structure(StructureKind::Remains, q);
        w.magic.necro.origins.push((b, ActorKind::Shambler));
        let mut answer = Aim::new(q);
        answer.option = 4;
        let mut e = vec![];
        w.necro_cast(Spell::SpeakWithTheDead, answer, Power::Critical, &mut e);
        assert_eq!(e.len(), 2);
        assert!(w.necro_valid(Spell::SpeakWithTheDead, answer).is_err());
        assert!(w.resolve_undead(Command::Harvest(q), &mut e) > 0);
        assert_eq!(w.resolve_undead(Command::Harvest(q), &mut e), cost::FREE);
        assert_eq!(w.resolve_undead(Command::Prepare, &mut e), 50 * cost::WAIT);
        w.resolve_undead(Command::Name, &mut e);
        cast(&mut w, Spell::AssembleUndead, p, Power::Critical);
        let id = w.companion().unwrap();
        let at = w.actor(id).pos;
        assert_eq!(w.actor(id).name, book().names[1]);
        assert!(w.servant(id).unwrap().body.heavy);
        assert!(w.necro_valid(Spell::CorpseExplosion, Aim::new(at)).is_err());
        let mut vow = Aim::new(at);
        assert!(w.necro_valid(Spell::LastService, vow).is_err());
        vow.option = 1;
        w.necro_valid(Spell::LastService, vow).unwrap();
        w.necro_cast(Spell::LastService, vow, Power::Normal, &mut e);
        assert!(!w.last_service(Hurt::Light, &mut e));
        assert!(w.last_service(Hurt::Mortal, &mut e));
        assert!(!w.last_service(Hurt::Serious, &mut e));
        assert!(w.necro_rebuilding() && w.magic.necro.parts.heart == 1 && !w.actor(id).alive);
    }
    #[test]
    fn a_scout_walks_while_the_body_stays_put_and_a_skull_can_be_reclaimed() {
        let mut w = room();
        let p = w.player().pos;
        let q = p.offset(2, 0);
        let id = summon(&mut w, q);
        cast(&mut w, Spell::BorrowedEyes, q, Power::Normal);
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, p);
        assert_eq!(w.necro_focus(), Some(q.offset(1, 0)));
        assert_eq!(w.actor(id).pos, q.offset(1, 0));
        w.necro_hurt(id, 1, &mut vec![]);
        assert_eq!(w.necro_focus(), None);
        let skull = p.offset(0, 1);
        w.perform(Action::Undead(Command::SetSkull(skull)));
        cast(&mut w, Spell::BorrowedEyes, skull, Power::Critical);
        assert_eq!(w.necro_focus(), Some(skull));
        w.perform(Action::Undead(Command::EndEyes));
        w.perform(Action::Undead(Command::TakeSkull(skull)));
        assert_eq!(w.necro_focus(), None);
        assert!(!w.necro_skull(skull));
    }
    #[test]
    fn an_explosion_shatters_urns_and_distinguishes_blood_and_rot() {
        let mut w = room();
        let p = w.player().pos.offset(5, 0);
        let b = w.spawn_structure(StructureKind::Remains, p);
        w.magic.necro.origins.push((b, ActorKind::RivalLooter));
        let flask = w
            .spawn_item(ItemKind::OilFlask, ItemLocation::Ground(p.offset(2, 0)))
            .unwrap();
        let victim = w.spawn_actor(ActorKind::RatPack, p.offset(1, 0)).unwrap();
        cast(&mut w, Spell::CorpseExplosion, p, Power::Normal);
        assert!(!w.actor(victim).alive);
        assert_eq!(w.item(flask).location, ItemLocation::Gone);
        assert_eq!(w.liquid_at(p), Some(Liquid::Blood));
        assert_eq!(w.liquid_at(p.offset(2, 0)), Some(Liquid::Oil));
        assert!(w.clouds.is_empty());
        let b = w.spawn_structure(StructureKind::Remains, p);
        w.magic.necro.origins.push((b, ActorKind::Shambler));
        cast(&mut w, Spell::CorpseExplosion, p, Power::Normal);
        assert_eq!(w.clouds.last().unwrap().pos, p);
    }
    #[test]
    fn pallbearers_drop_the_same_load_and_body_when_time_runs_out() {
        let mut w = room();
        let p = w.player().pos;
        let q = p.offset(1, 0);
        let b = w.spawn_structure(StructureKind::Remains, q);
        cast(&mut w, Spell::Pallbearers, q, Power::Critical);
        let item = w
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(p))
            .unwrap();
        let mut events = vec![];
        assert_ne!(
            w.resolve_undead(Command::Load(None, item), &mut events),
            cost::FREE
        );
        assert_ne!(w.resolve_undead(Command::Carry(q), &mut events), cost::FREE);
        let (_, c, cap) = w.cargo(None).unwrap();
        assert_eq!(cap, 32);
        assert_eq!(w.item(item).location, ItemLocation::Container(c));
        assert!(w.structure(b).gone);
        tick(&mut w, 999);
        assert!(w.necro_bier().is_some());
        tick(&mut w, 1);
        assert!(w.necro_bier().is_none());
        assert_eq!(w.item(item).location, ItemLocation::Ground(q));
        assert!(!w.structure(b).gone);
    }
    #[test]
    fn the_necromancer_takes_their_dead_and_learning_to_another_field_and_leaves_the_spill() {
        let bg = Background::Necromancer;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        w.no_wandering = true;
        if !w.at_camp() {
            w.travel(&mut vec![]);
        }
        assert!(w.at_camp());
        w.learn_field(1);
        let id = w
            .spawn_item(
                ItemKind::NecromancySpellbook,
                ItemLocation::Container(w.player_bag().unwrap()),
            )
            .unwrap();
        // Force an ordinary successful study roll.
        for seed in 0..1000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == (5, 6) {
                w.play_rng = crate::rng::Rng::new(seed);
                break;
            }
        }
        let s = Spell::ShroudOfTheDead;
        w.perform(Action::StudySpell(id, s));
        assert!(w.knows_spell(s));
        // The trail marker itself can carry an impassable signpost.
        let p = around(w.camp.trailhead.unwrap())
            .find(|&p| w.is_passable(p) && w.liquid_at(p).is_none() && !w.burning(p))
            .expect("dry ground beside the trail");
        w.splash(p, Liquid::Oil, &mut vec![]);
        assert_eq!(w.liquid_at(p), Some(Liquid::Oil));
        w.magic.necro.skulls.push(p);
        w.build_companion(Body::default(), 1, 3, false, &mut vec![]);
        let (_, pack, _) = w.cargo(w.companion()).unwrap();
        w.spawn_item(ItemKind::Sword, ItemLocation::Container(pack))
            .unwrap();
        let mut shelf = MemoryShelf::default();
        for dest in [1, 0] {
            if !w.at_camp() {
                w.travel(&mut vec![]);
            }
            move_field(&mut w, dest, &mut shelf, &mut |_| {}).unwrap();
            let ally = w.actor(w.companion().unwrap());
            assert!(ally.alive);
            assert_eq!(ally.hits_taken, 1);
            assert_eq!(ally.extra_hits, 3);
            assert_eq!(ally.pos.level, w.player().pos.level);
            let (_, pack, _) = w.cargo(w.companion()).unwrap();
            let load = w.container(pack).items();
            assert_eq!(load.len(), 1);
            assert_eq!(w.item(load[0].0).kind, ItemKind::Sword);
            assert_eq!(w.item(load[0].0).location, ItemLocation::Container(pack));
            assert!(w.knows_spell(s));
            assert_eq!(w.school_rating(School::Necromancy), 4);
            assert_eq!(w.necro_skull(p), dest == 0);
            assert_eq!(w.liquid_at(p) == Some(Liquid::Oil), dest == 0);
        }
    }
}
