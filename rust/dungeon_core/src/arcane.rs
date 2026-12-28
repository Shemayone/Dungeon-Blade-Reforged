//! Arcane spell targeting and resolution. A cast and its preview trace the
//! same rays. Timers use the expedition clock in whole turns.
use crate::action::cost;
use crate::combat::Family;
use crate::liquids::Liquid;
use crate::puzzle::PuzzleAct;
use crate::schedule::TURN;
use crate::spells::{Aim, Power, School, Spell};
use crate::wound::{classify, Hurt};
use crate::{
    Action, ActorId, Dir8, Event, GridPos, ItemId, ItemKind, ItemLocation, Location, Modifier,
    OpenState, Scenery, Severity, Sound, StructureId, StructureKind, Stuck, World,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Arcane {
    pub shield: u8,
    pub mist_until: u64,
    pub orb_until: u64,
    pub wall_until: u64,
    pub wall: Vec<GridPos>,
    pub wall_locked: u64,
    pub dark: Option<(GridPos, u64)>,
    pub footsteps: Option<Footsteps>,
    penalty_until: u64,
    dizzy_until: u64,
    warned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footsteps {
    pub at: GridPos,
    pub until: u64,
    next: u64,
    toward: Option<GridPos>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    wind: Wind,
    hands: Hands,
    shield: Shield,
    mist: Mist,
    orb: Orb,
    steps: Steps,
    black: Black,
    lightning: Lightning,
    wall: Wall,
    hand: Hand,
}

#[derive(Deserialize)]
struct Wind {
    push: (u32, u32),
    damage: i32,
    slam: i32,
    noise: i32,
}
#[derive(Deserialize)]
struct Hands {
    damage: Vec<i32>,
    ignite: u32,
    burn: u64,
}
#[derive(Deserialize)]
struct Shield {
    charges: (u8, u8),
    penalty: i32,
    penalty_turns: u64,
}
#[derive(Deserialize)]
struct Mist {
    turns: (u64, u64),
    warning: u64,
    dizzy: u64,
}
#[derive(Deserialize)]
struct Orb {
    turns: (u64, u64),
    radius: i32,
    backlash: u64,
}
#[derive(Deserialize)]
struct Steps {
    stride: i32,
    turns: u64,
    noise: i32,
    backlash: i32,
}
#[derive(Deserialize)]
struct Black {
    base: i32,
    per_degree: i32,
    cap: i32,
    critical: i32,
    radius: i32,
    darkness: u64,
    backlash: u64,
}
#[derive(Deserialize)]
struct Lightning {
    damage: Vec<i32>,
    critical_targets: usize,
    critical_min: i32,
    jump: u32,
    water_radius: u32,
    water_damage: i32,
    wet_bonus: i32,
    metal_bonus: i32,
    stun: u32,
    noise: i32,
}
#[derive(Deserialize)]
struct Wall {
    width: (i32, i32),
    turns: (u64, u64),
    lock: u64,
}
#[derive(Deserialize)]
struct Hand {
    weight: u32,
    per_rank: u32,
    above: u8,
    reach: (u32, u32),
    blade: i32,
    pot: i32,
    light: i32,
    heavy: i32,
}

fn rules() -> &'static Rules {
    static DATA: OnceLock<Rules> = OnceLock::new();
    DATA.get_or_init(|| {
        let r: Rules =
            ron::from_str(include_str!("../../../data/arcane.ron")).expect("data/arcane.ron");
        assert!(!r.hands.damage.is_empty() && !r.lightning.damage.is_empty());
        assert!(r.hands.ignite <= 100 && r.lightning.stun <= 100 && r.wall.width.0 > 0);
        r
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    direction: String,
    blocked: String,
    no_target: String,
    wall_space: String,
    wall_locked: String,
    wall_gone: String,
    too_heavy: String,
    no_hand: String,
    hand_far: String,
    hand_falls: String,
    hand_shift: String,
    hand_open: String,
    hand_close: String,
    hand_roll: String,
    hand_bonus: String,
    hit: String,
    slam: String,
    burn: String,
    shield: String,
    shield_gone: String,
    mist_refuse: String,
    mist_warn: String,
    mist_end: String,
    mist_dizzy: String,
    orb_gone: String,
    orb_bar: String,
    dark: String,
    stunned: String,
}
fn words() -> &'static Words {
    static DATA: OnceLock<Words> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/arcane.ron"
        )))
        .expect("data/text/arcane.ron")
    })
}

fn say(events: &mut Vec<Event>, message: impl Into<String>) {
    events.push(Event::Message(message.into()));
}

pub(crate) fn dark_radius() -> i32 {
    rules().black.radius
}

fn value<T: Copy>(pair: (T, T), power: Power) -> T {
    if power == Power::Critical {
        pair.1
    } else {
        pair.0
    }
}

/// How far the wizard's light shines.
pub(crate) fn orb_reach() -> i32 {
    rules().orb.radius
}

impl Arcane {
    /// The turn a shield that turned on its caster stops costing Defence.
    pub(crate) fn penalty_until(&self) -> u64 {
        self.penalty_until
    }

    /// The turn a mist gone wrong lets its caster act again.
    pub(crate) fn dizzy_until(&self) -> u64 {
        self.dizzy_until
    }

    /// For the test scripts: every one of these spells at once, good and
    /// gone wrong.
    pub(crate) fn qa_all(&mut self, at: GridPos, now: u64) {
        self.shield = 3;
        self.mist_until = now + 30;
        self.orb_until = now + 320;
        self.wall_until = now + 15;
        self.footsteps = Some(Footsteps {
            at,
            until: now + 10,
            next: now + 1,
            toward: None,
        });
        self.penalty_until = now + 10;
        self.dizzy_until = now + 3;
    }
}

impl World {
    pub fn arcane(&self) -> &Arcane {
        &self.magic.arcane
    }

    pub fn mistform(&self) -> bool {
        self.arcane().mist_until > self.turn()
    }

    pub fn orb_radius(&self) -> Option<i32> {
        (self.arcane().orb_until > self.turn() && !self.darkened()).then(|| rules().orb.radius)
    }

    pub fn orb_meter(&self) -> Option<(String, f32)> {
        self.orb_radius()?;
        let left = self.arcane().orb_until.saturating_sub(self.turn());
        Some((
            words().orb_bar.replace("{turns}", &left.to_string()),
            left as f32 / rules().orb.turns.0.max(1) as f32,
        ))
    }

    pub(crate) fn arcane_dark(&self, at: GridPos) -> bool {
        self.arcane().dark.is_some_and(|(p, until)| {
            until > self.turn() && p.level == at.level && p.distance(at) <= dark_radius() as u32
        })
    }

    pub fn force_wall(&self, at: GridPos) -> bool {
        self.arcane().wall_until > self.turn() && self.arcane().wall.contains(&at)
    }

    /// Transparent walls stop missiles and magic on both their own
    /// squares and those beyond them.
    pub fn barrier_between(&self, from: GridPos, to: GridPos) -> bool {
        if from.level != to.level {
            return true;
        }
        if self.arcane().wall_until <= self.turn() {
            return false;
        }
        self.force_wall(to)
            || !crate::path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.force_wall(GridPos::new(from.level, x, y))
            })
    }

    pub fn arcane_defence(&self) -> i32 {
        if self.arcane().penalty_until > self.turn() {
            -rules().shield.penalty
        } else {
            0
        }
    }

    /// Called only after a physical attack has beaten Defence.
    pub(crate) fn arcane_deflect(&mut self, events: &mut Vec<Event>) -> bool {
        let count = &mut self.magic.arcane.shield;
        if *count == 0 {
            return false;
        }
        *count -= 1;
        if *count == 0 {
            say(events, &words().shield_gone);
        } else {
            say(
                events,
                words().shield.replace("{charges}", &count.to_string()),
            );
        }
        true
    }

    pub(crate) fn dismiss_arcane(&mut self, s: Spell, events: &mut Vec<Event>) -> u32 {
        match s {
            Spell::Mistform if self.mistform() => self.reform(events),
            Spell::WizardLightOrb if self.arcane().orb_until > 0 => {
                self.magic.arcane.orb_until = 0;
                say(events, &words().orb_gone);
            }
            Spell::WallOfForce if self.arcane().wall_locked > self.turn() => {
                say(events, &words().wall_locked)
            }
            Spell::WallOfForce if self.arcane().wall_until > 0 => {
                self.magic.arcane.wall.clear();
                self.magic.arcane.wall_until = 0;
                self.magic.arcane.wall_locked = 0;
                say(events, &words().wall_gone);
            }
            _ => {}
        }
        cost::FREE
    }

    fn mist_ground(&self, at: GridPos) -> bool {
        let Some(cell) = self.levels.get(at.level).and_then(|l| l.cell(at.x, at.y)) else {
            return false;
        };
        !self.force_wall(at)
            && !cell.tile.is_opaque()
            && self.camp_tile(at) != Some('x')
            && cell.structures.iter().all(|&id| {
                let st = self.structure(id);
                !st.blocks_movement()
                    || matches!(
                        st.kind,
                        StructureKind::Door
                            | StructureKind::BuriedEntrance
                            | StructureKind::Capstone
                            | StructureKind::Portcullis
                            | StructureKind::SecretDoor
                            | StructureKind::Shaft
                    )
            })
    }

    fn reform(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let mut queue = VecDeque::from([here]);
        let mut seen = HashSet::from([here]);
        // Find a genuine floor on this side of any supernatural seal.
        while let Some(at) = queue.pop_front() {
            if self.is_passable(at)
                && !self.actor_at(at).is_some_and(|id| id != ActorId::PLAYER)
                && !self.traps().iter().any(|t| t.pos == at && t.is_open_pit())
            {
                if at != here {
                    self.arcane_move(ActorId::PLAYER, at, events);
                }
                self.magic.arcane.mist_until = 0;
                self.magic.arcane.warned = false;
                say(events, &words().mist_end);
                return;
            }
            for d in Dir8::ALL {
                let (x, y) = d.delta();
                let next = at.offset(x, y);
                if seen.insert(next) && self.mist_ground(next) {
                    queue.push_back(next);
                }
            }
        }
        // A temporary obstruction has sealed the last floor. Try again
        // next turn instead of stranding the player inside a door.
        self.magic.arcane.mist_until = self.turn() + 1;
    }

    pub(crate) fn mist_action(&mut self, action: Action, events: &mut Vec<Event>) -> Option<u32> {
        if matches!(
            action,
            Action::Wait | Action::Stop | Action::SetPace(_) | Action::DismissArcane(_)
        ) {
            return None;
        }
        if self.arcane().dizzy_until > self.turn() {
            say(events, &words().mist_dizzy);
            return Some(cost::WAIT);
        }
        if !self.mistform() {
            return None;
        }
        let from = self.player().pos;
        let mut at = from;
        let mut spent = cost::STEP;
        match action {
            Action::Move(d) | Action::StepBack(d) | Action::Run(d) | Action::Sneak(d) => {
                if let Some(right) = d.faces_right() {
                    self.player_mut().facing_right = right;
                }
                let (x, y) = d.delta();
                // Pass right through bodies. Never put two actors on
                // the same square, even while the mist is in effect.
                loop {
                    at = at.offset(x, y);
                    if !self.camp_edge(from, at) || !self.mist_ground(at) {
                        events.push(Event::Blocked);
                        return Some(cost::FREE);
                    }
                    if self.actor_at(at).is_none() {
                        break;
                    }
                    spent += cost::STEP;
                    if u64::from(spent / cost::STEP) > self.arcane().mist_until - self.turn() {
                        events.push(Event::Blocked);
                        return Some(cost::FREE);
                    }
                }
            }
            Action::TakeStair => {}
            _ => {
                say(events, &words().mist_refuse);
                return Some(cost::FREE);
            }
        }
        let tile = self.levels[at.level].tile(at.x, at.y);
        if let Some(change) = tile.level_change() {
            let arrival = GridPos::new((at.level as i32 + change) as usize, at.x, at.y);
            if self.camp.level == Some(arrival.level)
                || !self.mist_ground(arrival)
                || self.actor_at(arrival).is_some()
            {
                events.push(Event::Blocked);
                return Some(cost::FREE);
            }
            if at != from {
                self.arcane_move(ActorId::PLAYER, at, events);
            }
            self.player_mut().pos = arrival;
            events.push(Event::LevelChanged { down: change > 0 });
        } else if at == from {
            events.push(Event::Blocked);
            return Some(cost::FREE);
        } else {
            self.arcane_move(ActorId::PLAYER, at, events);
        }
        Some(spent)
    }

    fn arcane_move(&mut self, actor: ActorId, to: GridPos, events: &mut Vec<Event>) {
        let from = self.actor(actor).pos;
        self.actor_mut(actor).pos = to;
        events.push(Event::ActorMoved { actor, from, to });
    }

    pub(crate) fn arcane_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        if self.arcane().mist_until != 0 {
            let left = self.arcane().mist_until.saturating_sub(now);
            if left == 0 {
                self.reform(events);
            } else if left <= rules().mist.warning && !self.arcane().warned {
                self.magic.arcane.warned = true;
                say(
                    events,
                    words().mist_warn.replace("{turns}", &left.to_string()),
                );
            }
        }
        let state = &mut self.magic.arcane;
        if state.dark.is_some_and(|(_, until)| until <= now) {
            state.dark = None;
        }
        if state.penalty_until <= now {
            state.penalty_until = 0;
        }
        if state.dizzy_until <= now {
            state.dizzy_until = 0;
        }
        if state.wall_locked <= now {
            state.wall_locked = 0;
        }
        for s in [Spell::WizardLightOrb, Spell::WallOfForce] {
            let until = if s == Spell::WizardLightOrb {
                self.arcane().orb_until
            } else {
                self.arcane().wall_until
            };
            if until != 0 && until <= now {
                self.dismiss_arcane(s, events);
            }
        }
        if let Some(mut feet) = self.magic.arcane.footsteps.take() {
            while feet.next <= now && feet.next < feet.until {
                if let Some(goal) = feet.toward {
                    if let Some(d) = Dir8::toward(feet.at, goal) {
                        let (x, y) = d.delta();
                        let next = feet.at.offset(x, y);
                        if self.is_passable(next) {
                            feet.at = next;
                        }
                    }
                }
                self.make_noise(
                    feet.at,
                    rules().steps.noise,
                    Sound::Step,
                    ActorId::PLAYER,
                    true,
                    events,
                );
                feet.next += 1;
            }
            if feet.until > now {
                self.magic.arcane.footsteps = Some(feet);
            }
        }
    }

    // A grate interrupts a gust or a thrown item. Lightning travels
    // through iron bars but not through the stone of a closed door.
    fn spell_stops(&self, p: GridPos, lightning: bool) -> bool {
        self.force_wall(p)
            || self.blocks_sight(p)
            || (!lightning
                && self.levels[p.level].cell(p.x, p.y).is_some_and(|c| {
                    c.structures.iter().any(|&id| {
                        let s = self.structure(id);
                        matches!(
                            s.kind,
                            StructureKind::Portcullis
                                | StructureKind::VaultGate
                                | StructureKind::DeepSeal
                        ) && s.blocks_movement()
                    })
                }))
    }

    fn spell_ray(&self, from: GridPos, to: GridPos, lightning: bool) -> bool {
        from.level == to.level
            && !self.force_wall(to)
            && crate::path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.spell_stops(GridPos::new(from.level, x, y), lightning)
            })
    }

    fn bolt_path(&self, to: GridPos) -> Vec<GridPos> {
        let from = self.player().pos;
        let mut path = Vec::new();
        if from == to || from.level != to.level || !self.is_visible(to) {
            return path;
        }
        for (x, y) in crate::path::line_between((from.x, from.y), (to.x, to.y))
            .into_iter()
            .chain([(to.x, to.y)])
        {
            let at = GridPos::new(from.level, x, y);
            if self.spell_stops(at, false) {
                break;
            }
            path.push(at);
            if self.actor_at(at).is_some() {
                break;
            }
        }
        path
    }

    pub(crate) fn black_fire_target(&self, at: GridPos) -> Option<ActorId> {
        self.bolt_path(at)
            .last()
            .and_then(|&p| self.actor_at(p))
            .filter(|&id| self.combat_stats(id).is_some())
    }

    fn wall_tiles(a: Aim, width: i32) -> Vec<GridPos> {
        let half = width / 2;
        (-half..=half)
            .map(|d| {
                if a.option == 0 {
                    a.at.offset(d, 0)
                } else {
                    a.at.offset(0, d)
                }
            })
            .collect()
    }

    fn wall_space(&self, tiles: &[GridPos]) -> bool {
        tiles.iter().all(|&p| {
            (self.is_passable(p) || self.force_wall(p))
                && self.actor_at(p).is_none()
                && !self.traps().iter().any(|t| t.pos == p && t.is_open_pit())
        })
    }

    /// The diagonal cone follows the edge of each square around the
    /// caster. The three ranks thus keep the same widths in all directions.
    fn arcane_blast(&self, s: Spell, at: GridPos) -> Vec<GridPos> {
        let from = self.player().pos;
        let Some(dir) = Dir8::toward(from, at) else {
            return Vec::new();
        };
        let (x, y) = dir.delta();
        let mut out = Vec::new();
        for r in 1..=s.def().range as i32 {
            let side = if s == Spell::WindBlow { r - 1 } else { 0 };
            for d in -side..=side {
                let p = from.offset((r * x - d * y).clamp(-r, r), (r * y + d * x).clamp(-r, r));
                if !self.spell_ray(from, p, false) {
                    continue;
                }
                let Some(cell) = self.levels[p.level].cell(p.x, p.y) else {
                    continue;
                };
                if cell.tile.is_opaque() {
                    continue;
                }
                if !self.spell_stops(p, false)
                    || (s == Spell::FireHands
                        && cell
                            .structures
                            .iter()
                            .any(|&id| self.structure(id).kind == StructureKind::Door))
                {
                    out.push(p);
                }
            }
        }
        out
    }

    pub fn arcane_area(&self, s: Spell, a: Aim) -> Vec<GridPos> {
        self.arcane_effect_area(s, a, Power::Normal)
    }

    pub(crate) fn arcane_effect_area(&self, s: Spell, a: Aim, power: Power) -> Vec<GridPos> {
        match s {
            Spell::WindBlow | Spell::FireHands => self.arcane_blast(s, a.at),
            Spell::BlackFire => self.bolt_path(a.at),
            Spell::ChainLightning => self
                .chain_targets(a.at, power)
                .into_iter()
                .map(|(id, _)| self.actor(id).pos)
                .collect(),
            Spell::WallOfForce => self.wall_placement(a, power),
            Spell::Telekinesis | Spell::PhantomFootsteps => {
                std::iter::once(a.at).chain(a.to).collect()
            }
            _ => vec![self.player().pos],
        }
    }

    pub(crate) fn arcane_valid(&self, s: Spell, a: Aim) -> Result<(), String> {
        use Spell::*;
        let here = self.player().pos;
        let t = words();
        if !matches!(
            s,
            WindBlow | FireHands | BlackFire | WizardLightOrb | SpellShield | Mistform
        ) && !self.spell_ray(here, a.at, s == ChainLightning)
        {
            return Err(t.blocked.clone());
        }
        match s {
            LeaveNoMark | TheWayWeCame => self.elven_valid(s),
            WindBlow | FireHands if here == a.at => Err(t.direction.clone()),
            WindBlow | FireHands if self.arcane_blast(s, a.at).is_empty() => Err(t.blocked.clone()),
            BlackFire if self.black_fire_target(a.at).is_none() => Err(t.no_target.clone()),
            ChainLightning
                if a.at == here
                    || !self
                        .actor_at(a.at)
                        .is_some_and(|id| self.combat_stats(id).is_some()) =>
            {
                Err(t.no_target.clone())
            }
            WallOfForce if self.arcane().wall_locked > self.turn() => Err(t.wall_locked.clone()),
            WallOfForce if a.option > 1 || !self.wall_space(&self.arcane_area(s, a)) => {
                Err(t.wall_space.clone())
            }
            PhantomFootsteps
                if !self.is_passable(a.at)
                    || a.to.is_some_and(|p| {
                        p.level != here.level
                            || !self.is_visible(p)
                            || !self.is_passable(p)
                            || !self.spell_ray(a.at, p, false)
                    }) =>
            {
                Err(t.blocked.clone())
            }
            Telekinesis => self.tele_target(a).map(|_| ()),
            _ => Ok(()),
        }
    }

    fn arcane_damage(&mut self, id: ActorId, damage: i32, events: &mut Vec<Event>) {
        if !self.actor(id).alive {
            return;
        }
        if id == ActorId::PLAYER {
            self.hurt_player_with(damage, Location::Body, self.player().kind, false, events);
            return;
        }
        let Some(stats) = self.combat_stats(id) else {
            return;
        };
        let hits = match classify(damage, stats.threshold) {
            Hurt::None => 0,
            Hurt::Graze(_) | Hurt::Light => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => stats.hits + self.actor(id).extra_hits + self.out_of_tier(id) as u32,
        };
        if self.is_visible(self.actor(id).pos) {
            say(
                events,
                words()
                    .hit
                    .replace("{target}", self.actor(id).kind.name())
                    .replace("{damage}", &damage.max(0).to_string())
                    .replace("{hits}", &hits.to_string()),
            );
        }
        self.hurt_creature(id, hits, events);
    }

    fn put_down(&mut self, id: ItemId, to: GridPos) {
        self.detach(id);
        self.reattach(id, ItemLocation::Ground(to), None);
    }

    fn quench(&mut self, at: GridPos) {
        self.extinguish_at(at);
        if let Some(cell) = self.levels[at.level].cell(at.x, at.y) {
            for &id in &cell.items {
                self.items[id.0 as usize].lit = false;
            }
            for &id in &cell.structures {
                if self.eternal_brazier(id).is_some() {
                    continue;
                }
                let st = &mut self.structures[id.0 as usize];
                if st.kind == StructureKind::Brazier {
                    st.state = OpenState::Closed;
                }
            }
        }
        if self.player().pos == at {
            for id in self.player().equipment.into_iter().flatten() {
                self.items[id.0 as usize].lit = false;
            }
        }
    }

    fn gust_actor(&mut self, id: ActorId, dir: Dir8, power: Power, events: &mut Vec<Event>) {
        let r = &rules().wind;
        let (x, y) = dir.delta();
        let mut harm = r.damage * multiplier(power);
        self.actor_mut(id).grabbing = false;
        for _ in 0..value(r.push, power) {
            let from = self.actor(id).pos;
            let to = from.offset(x, y);
            if !self.force_wall(to) {
                self.shatter_at(to, events);
            }
            if !self.is_passable(to) || self.actor_at(to).is_some() {
                harm += r.slam;
                self.actor_mut(id).next_time += TURN;
                if id != ActorId::PLAYER && self.is_visible(from) {
                    say(
                        events,
                        words().slam.replace("{target}", self.actor(id).kind.name()),
                    );
                }
                if let Some(other) = self.actor_at(to) {
                    self.arcane_damage(other, r.damage, events);
                }
                break;
            }
            self.arcane_move(id, to, events);
            if id == ActorId::PLAYER {
                self.tread(from, false, events);
            } else {
                self.gust_trap(id, to, events);
                if !self.actor(id).alive {
                    return;
                }
                self.trip_line(id, to, events);
            }
            if self.traps().iter().any(|t| t.pos == to && t.is_open_pit()) {
                break;
            }
        }
        if let Some(st) = self.combat_stats(id) {
            harm -= st.armour;
        }
        self.arcane_damage(id, harm, events);
    }

    fn wind_blow(&mut self, at: GridPos, power: Power, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if power == Power::Reversed {
            if let Some(d) = Dir8::toward(at, here) {
                self.gust_actor(ActorId::PLAYER, d, power, events);
            }
        } else {
            // Strike the farthest rank first. A body already thrown
            // forward must never be picked up twice by the same gust.
            let cells = self.arcane_blast(Spell::WindBlow, at);
            let targets: Vec<_> = cells.iter().map(|&p| (p, self.actor_at(p))).collect();
            for (p, target) in targets.into_iter().rev() {
                let Some(dir) = Dir8::toward(here, p) else {
                    continue;
                };
                self.quench(p);
                self.shatter_at(p, events);
                let (x, y) = dir.delta();
                let next = p.offset(x, y);
                if self.is_passable(next) && !self.covered(p) {
                    let loose = self.levels[p.level].cell(p.x, p.y).unwrap().items.clone();
                    for id in loose {
                        self.put_down(id, next);
                    }
                }
                if let Some(id) = target.filter(|&id| self.actor(id).alive) {
                    self.gust_actor(id, dir, power, events);
                }
            }
        }
        self.make_noise(
            here,
            rules().wind.noise,
            Sound::SwingHeavy,
            ActorId::PLAYER,
            true,
            events,
        );
    }

    fn gust_trap(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        if !self
            .combat_stats(id)
            .is_some_and(|s| s.family != Family::Spirit)
        {
            return;
        }
        let Some(n) = self.traps().iter().position(|t| {
            t.pos == to && t.on.is_none() && (t.reset || t.is_armed() || t.is_open_pit())
        }) else {
            return;
        };
        let trap = self.traps()[n].clone();
        if trap.reset {
            self.creature_treads(id, to, events);
            return;
        }
        if trap.is_armed() {
            self.spring(n, self.player().pos, false, events);
        }
        if self.actor(id).alive {
            self.hurt_creature(id, crate::snare::hits_of(trap.kind), events);
        }
    }

    fn fire_hands(&mut self, at: GridPos, power: Power, events: &mut Vec<Event>) {
        let r = &rules().hands;
        let here = self.player().pos;
        let mut noticed = Vec::new();
        for p in self.arcane_blast(Spell::FireHands, at) {
            let rank = (p.x - here.x).abs().max((p.y - here.y).abs()) as usize;
            if let Some(id) = self.actor_at(p) {
                if let Some(st) = self.combat_stats(id) {
                    let mut damage = r.damage[(rank - 1).min(r.damage.len() - 1)];
                    if st.traits.burns {
                        damage *= 2;
                    }
                    if st.traits.spirit {
                        damage /= 2;
                    }
                    self.arcane_damage(id, damage * multiplier(power), events);
                }
            }
            if self.wet(p) {
                self.extinguish_at(p);
                continue;
            }
            if self.liquid_at(p) == Some(Liquid::Oil)
                || power == Power::Critical
                || self.play_rng.percent(r.ignite)
            {
                self.kindle_by_player(p, &mut noticed, events);
            }
        }
        self.make_noise(
            here,
            rules().wind.noise,
            Sound::FlameLit,
            ActorId::PLAYER,
            true,
            events,
        );
    }

    /// Direct fire from the looter's hands or enchanted flame. Ambient
    /// fire and other actors' attacks never witness a trespass here.
    pub(crate) fn kindle_by_player(
        &mut self,
        p: GridPos,
        noticed: &mut Vec<usize>,
        events: &mut Vec<Event>,
    ) {
        use ItemKind::*;
        let Some(cell) = self.levels[p.level].cell(p.x, p.y) else {
            return;
        };
        let (items, objects) = (cell.items.clone(), cell.structures.clone());
        let mut fuel = self.molds.contains(&p)
            || self.liquid_at(p) == Some(Liquid::Oil)
            || self.actor_at(p).is_some_and(|id| {
                self.combat_stats(id)
                    .is_some_and(|s| !s.traits.spirit && !s.traits.stone)
            });
        for id in items {
            let item = self.item(id);
            let name = item.display_name();
            match item.kind {
                Amphora if Liquid::in_amphora(item) == Some(Liquid::Oil) => {
                    self.shatter_amphora(id, p, events)
                }
                OilFlask | BrightOil | FlaskOfSpirits | FirePot => {
                    self.destroy_item(id);
                    self.splash(p, Liquid::Oil, events);
                }
                Torch | OilLamp | GraveLamp if item.fuel > 0 && !item.eternal() => {
                    self.items[id.0 as usize].lit = true
                }
                Scroll | ArcaneSpellbook | BloodSpellbook | NecromancySpellbook | SpellScroll
                | Plank | BurialCloth | Rope | PartedRope | Bandage | BogHerbs | Woundwort
                | Vervain | Monkshood | PineResin | Bow | HornBow | LongBow | Quarterstaff
                | Arrows | Bolts | Sling | Wax => {
                    self.destroy_item(id);
                }
                kind if kind.worn().cloth => self.destroy_item(id),
                _ => continue,
            }
            say(events, words().burn.replace("{thing}", &name));
            fuel = true;
        }
        for id in objects {
            let st = self.structure(id);
            if st.gone {
                continue;
            }
            let kind = st.kind;
            match kind {
                StructureKind::Scenery(
                    Scenery::Bush | Scenery::DeadTree | Scenery::Reeds | Scenery::Herb(_),
                ) => self.remove_structure(id),
                StructureKind::Door | StructureKind::Chest | StructureKind::Coffin
                    if !st.broken =>
                {
                    if kind.is_burial() {
                        self.spell_lifts_lid(id, noticed, events);
                    }
                    let s = &mut self.structures[id.0 as usize];
                    s.state = OpenState::Open;
                    s.locked = false;
                    s.broken = true;
                    s.stuck = Stuck::No;
                    s.spiked = false;
                    self.spring_attached(id, events);
                    if kind.is_burial() {
                        self.unseal(id, events, true);
                        self.disturb(p, events);
                    }
                }
                _ => continue,
            }
            say(events, words().burn.replace("{thing}", kind.name()));
            fuel = true;
        }
        if fuel {
            self.ignite_at(p, rules().hands.burn, events);
        }
    }

    fn black_fire(&mut self, at: GridPos, power: Power, degrees: u32, events: &mut Vec<Event>) {
        let Some(id) = self.black_fire_target(at) else {
            return;
        };
        let hit = self.actor(id).pos;
        let r = &rules().black;
        let damage = if power == Power::Critical {
            r.critical
        } else {
            (r.base + degrees as i32 * r.per_degree).min(r.cap)
        };
        self.arcane_damage(id, damage * multiplier(power), events);
        if !self.actor(id).alive || power == Power::Critical {
            self.magic.arcane.dark = Some((hit, self.turn() + r.darkness));
            for dy in -r.radius..=r.radius {
                for dx in -r.radius..=r.radius {
                    let p = hit.offset(dx, dy);
                    if self.arcane_dark(p) && self.spell_ray(hit, p, false) {
                        self.quench(p);
                    }
                }
            }
            say(events, &words().dark);
        }
    }

    fn electrified_water(&self, start: GridPos) -> Vec<GridPos> {
        let mut found = Vec::new();
        if !self.wet(start) {
            return found;
        }
        found.push(start);
        let mut i = 0;
        while i < found.len() {
            let at = found[i];
            i += 1;
            for d in [Dir8::N, Dir8::E, Dir8::S, Dir8::W] {
                let (x, y) = d.delta();
                let next = at.offset(x, y);
                if next.distance(start) <= rules().lightning.water_radius
                    && !found.contains(&next)
                    && self.wet(next)
                    && !self.spell_stops(next, true)
                {
                    found.push(next);
                }
            }
        }
        found
    }

    fn metal_armour(&self, id: ActorId) -> bool {
        // Creatures have a single armour rating instead of kit slots.
        // Shells, stone, and spirits do not count as worn metal.
        self.actor(id)
            .equipment
            .iter()
            .flatten()
            .any(|&item| self.item(item).kind.is_metal_armour())
            || self.combat_stats(id).is_some_and(|s| {
                s.armour > 0
                    && !s.traits.shell
                    && !s.traits.stone
                    && matches!(s.family, Family::Living | Family::Risen)
            })
    }

    /// Build the complete chain before anyone falls or spills blood.
    /// Water adds collateral strikes without using up any of the jumps.
    fn chain_targets(&self, at: GridPos, power: Power) -> Vec<(ActorId, i32)> {
        let r = &rules().lightning;
        let mut strikes = Vec::new();
        let mut water = Vec::new();
        let critical = power == Power::Critical;
        let count = if critical {
            r.critical_targets
        } else if power == Power::Reversed {
            2
        } else {
            r.damage.len()
        };
        let mut target = if power == Power::Reversed {
            Some(ActorId::PLAYER)
        } else {
            self.actor_at(at)
        };
        for n in 0..count {
            let Some(id) = target else {
                break;
            };
            let pos = self.actor(id).pos;
            let mut damage = r.damage.get(n).copied().unwrap_or(r.critical_min);
            if critical {
                damage = damage.max(r.critical_min);
            }
            if self.metal_armour(id) {
                damage += r.metal_bonus;
            }
            if self.wet(pos) {
                damage += r.wet_bonus;
                for p in self.electrified_water(pos) {
                    if let Some(other) = self.actor_at(p) {
                        if !water.contains(&other) {
                            water.push(other);
                        }
                    }
                }
            }
            strikes.push((id, damage));
            target = self
                .actors()
                .filter(|(other, a)| {
                    a.alive
                        && *other != ActorId::PLAYER
                        && a.pos.level == pos.level
                        && a.pos.distance(pos) <= r.jump
                        && !strikes.iter().any(|(hit, _)| hit == other)
                        && self.combat_stats(*other).is_some()
                        && self.spell_ray(pos, a.pos, true)
                })
                .min_by_key(|(other, a)| (a.pos.distance(pos), !self.metal_armour(*other), *other))
                .map(|(id, _)| id);
        }
        for id in water {
            if let Some((_, damage)) = strikes.iter_mut().find(|(hit, _)| *hit == id) {
                *damage = (*damage).max(r.water_damage);
            } else {
                strikes.push((id, r.water_damage));
            }
        }
        for (id, damage) in &mut strikes {
            if self.combat_stats(*id).is_some_and(|s| s.traits.spirit) {
                *damage /= 2;
            }
        }
        strikes
    }

    fn lightning(&mut self, at: GridPos, power: Power, events: &mut Vec<Event>) {
        let r = &rules().lightning;
        for (id, damage) in self.chain_targets(at, power) {
            self.arcane_damage(id, damage * multiplier(power), events);
            if self.actor(id).alive
                && self.combat_stats(id).is_some_and(|s| !s.traits.spirit)
                && self.play_rng.percent(r.stun)
            {
                self.actor_mut(id).next_time += TURN;
                if self.is_visible(self.actor(id).pos) {
                    say(
                        events,
                        words()
                            .stunned
                            .replace("{target}", self.actor(id).kind.name()),
                    );
                }
            }
        }
        self.make_noise(
            self.player().pos,
            r.noise,
            Sound::WraithShriek,
            ActorId::PLAYER,
            true,
            events,
        );
    }

    fn wall_placement(&self, a: Aim, power: Power) -> Vec<GridPos> {
        let r = &rules().wall;
        let wall = Self::wall_tiles(a, value(r.width, power));
        if power == Power::Reversed {
            let here = self.player().pos;
            return [Dir8::N, Dir8::E, Dir8::S, Dir8::W]
                .into_iter()
                .map(|d| {
                    let (x, y) = d.delta();
                    Self::wall_tiles(
                        Aim {
                            at: here.offset(x, y),
                            option: (x != 0) as u8,
                            to: None,
                        },
                        r.width.0,
                    )
                })
                .find(|v| self.wall_space(v))
                .unwrap_or_default();
        }
        if power == Power::Critical && !self.wall_space(&wall) {
            return Self::wall_tiles(a, r.width.0);
        }
        wall
    }

    fn place_wall(&mut self, a: Aim, power: Power, events: &mut Vec<Event>) {
        let r = &rules().wall;
        let wall = self.wall_placement(a, power);
        if wall.is_empty() {
            say(events, &words().wall_space);
            return;
        }
        self.magic.arcane.wall = wall;
        self.magic.arcane.wall_until =
            self.turn() + value(r.turns, power) * multiplier(power) as u64;
        self.magic.arcane.wall_locked = if power == Power::Reversed {
            self.turn() + r.lock
        } else {
            0
        };
    }

    fn tele_limit(&self, power: Power) -> u32 {
        let r = &rules().hand;
        let ranks = self.school_rating(School::Arcane).saturating_sub(r.above);
        (r.weight + u32::from(ranks) * r.per_rank)
            * if matches!(power, Power::Critical | Power::Doubled) {
                2
            } else {
                1
            }
    }

    fn tele_target(&self, a: Aim) -> Result<HandTarget, String> {
        let t = words();
        let p = a.at;
        let Some(cell) = self.levels.get(p.level).and_then(|l| l.cell(p.x, p.y)) else {
            return Err(t.no_hand.clone());
        };
        if let Some(to) = a.to {
            if to == p
                || to.level != p.level
                || !self.is_visible(to)
                || !self.is_passable(to)
                || !self.spell_ray(p, to, false)
                || self.barrier_between(self.player().pos, to)
            {
                return Err(t.blocked.clone());
            }
            if p.distance(to) > rules().hand.reach.1 {
                return Err(t.hand_far.clone());
            }
        }
        if !self.covered(p) {
            if let Some(&id) = cell.items.last() {
                if self.loaded_weight(id) > self.tele_limit(Power::Critical) {
                    return Err(t.too_heavy.clone());
                }
                return Ok(HandTarget::Loose(id));
            }
        }
        if a.to.is_some() {
            return Err(t.no_hand.clone());
        }
        if let Some(n) = self
            .found_traps_at(p)
            .into_iter()
            .find(|&n| self.traps()[n].is_armed() && !self.in_pit())
        {
            return Ok(HandTarget::Trap(n));
        }
        for &id in &cell.structures {
            let st = self.structure(id);
            if st.gone || st.hidden {
                continue;
            }
            if st.kind == StructureKind::Lever {
                if self.slab_lever(id).is_some() {
                    return Ok(HandTarget::Slab(id));
                }
                if let Some(n) = self
                    .puzzle_of(id)
                    .filter(|_| self.puzzle_acts(id).contains(&PuzzleAct::Pull))
                {
                    return Ok(HandTarget::Lever(id, n));
                }
            }
            if matches!(st.kind, StructureKind::Chest | StructureKind::Door)
                && !st.broken
                && !st.spiked
                && !st.locked
                && st.stuck == Stuck::No
                && !(st.state == OpenState::Open && self.actor_at(p).is_some())
            {
                return Ok(HandTarget::Lid(id));
            }
        }
        Err(t.no_hand.clone())
    }

    fn telekinesis(&mut self, a: Aim, power: Power, events: &mut Vec<Event>) {
        let Ok(target) = self.tele_target(a) else {
            return;
        };
        let t = words();
        let here = self.player().pos;
        match target {
            HandTarget::Loose(id) => {
                if self.loaded_weight(id) > self.tele_limit(power) {
                    say(events, &t.too_heavy);
                    return;
                }
                let name = self.item(id).display_name();
                say(events, t.hand_shift.replace("{item}", &name));
                if power == Power::Reversed {
                    self.tele_throw(id, here, power, events);
                } else if let Some(to) = a.to {
                    if a.at.distance(to) > value(rules().hand.reach, power) {
                        say(events, &t.hand_far);
                        return;
                    }
                    self.tele_throw(id, to, power, events);
                } else {
                    self.put_down(id, here);
                    let (msg, done) = self.take(id);
                    if done {
                        events.push(msg);
                        self.study(id, events);
                    } else {
                        say(events, t.hand_falls.replace("{item}", &name));
                    }
                }
            }
            _ if power == Power::Reversed => {
                self.add_wound(Location::Body, Severity::Light, events)
            }
            HandTarget::Trap(n) => {
                self.disarm_from(n, a.at, events);
            }
            HandTarget::Slab(id) => {
                self.pull_slab_from(id, a.at, events);
            }
            HandTarget::Lever(id, n) => {
                self.pull_lever(n, id, events);
            }
            HandTarget::Lid(id) => {
                let st = &mut self.structures[id.0 as usize];
                let opening = st.state == OpenState::Closed;
                let kind = st.kind;
                st.state = if opening {
                    OpenState::Open
                } else {
                    OpenState::Closed
                };
                let (message, sound) = match (opening, kind) {
                    (true, StructureKind::Door) => (&t.hand_open, Sound::DoorOpen),
                    (false, StructureKind::Door) => (&t.hand_close, Sound::DoorClose),
                    (true, _) => (&t.hand_open, Sound::LidOpen),
                    (false, _) => (&t.hand_close, Sound::LidClose),
                };
                say(events, message.replace("{thing}", kind.name()));
                self.make_noise(
                    a.at,
                    crate::noise::loud::DOOR,
                    sound,
                    ActorId::PLAYER,
                    true,
                    events,
                );
                if opening {
                    self.spring_attached(id, events);
                    if kind == StructureKind::Chest {
                        self.disturb(a.at, events);
                    }
                }
            }
        }
    }

    fn tele_throw(&mut self, id: ItemId, to: GridPos, power: Power, events: &mut Vec<Event>) {
        use ItemKind::*;
        let kind = self.item(id).kind;
        let r = &rules().hand;
        if let Some(other) = self.actor_at(to) {
            let hit = if other == ActorId::PLAYER {
                true
            } else if let Some(stats) = self.combat_stats(other) {
                let bonus = i32::from(self.school_rating(School::Arcane))
                    + i32::from(self.player().character.attribute(crate::Attribute::Wisdom));
                let roll = crate::combat::roll_attack(
                    &mut self.play_rng,
                    words().hand_roll.clone(),
                    vec![Modifier::new(&words().hand_bonus, bonus)],
                    stats.defence,
                );
                let hit = roll.hit;
                events.push(Event::Attack(roll));
                hit
            } else {
                false
            };
            if hit {
                let harm = match kind {
                    Knife | Dagger => r.blade,
                    Amphora | OilFlask | SmallPot | Urn | FirePot => r.pot,
                    _ => ((self.loaded_weight(id) / 10) as i32).clamp(r.light, r.heavy),
                };
                self.arcane_damage(other, harm * multiplier(power), events);
            }
        }
        match kind {
            Amphora | OilFlask => self.shatter_amphora(id, to, events),
            Urn => self.break_carried_urn(id, to, events),
            FirePot => {
                self.destroy_item(id);
                self.land_firepot(to, events);
            }
            SmallPot => {
                self.destroy_item(id);
                self.make_noise(
                    to,
                    crate::noise::loud::DOOR,
                    Sound::PotBreak,
                    ActorId::PLAYER,
                    true,
                    events,
                );
            }
            _ => self.put_down(id, to),
        }
    }

    pub(crate) fn arcane_cast(
        &mut self,
        s: Spell,
        a: Aim,
        power: Power,
        degrees: u32,
        events: &mut Vec<Event>,
    ) {
        use Spell::*;
        let now = self.turn();
        let r = rules();
        let here = self.player().pos;
        let reverse = power == Power::Reversed;
        let mult = multiplier(power) as u64;
        match s {
            LeaveNoMark | TheWayWeCame => self.elven_cast(s, power, events),
            WindBlow => self.wind_blow(a.at, power, events),
            FireHands if reverse => self.add_wound(Location::Body, Severity::Light, events),
            FireHands => self.fire_hands(a.at, power, events),
            SpellShield if reverse => {
                self.magic.arcane.penalty_until = now + r.shield.penalty_turns
            }
            SpellShield => self.magic.arcane.shield = value(r.shield.charges, power) * mult as u8,
            Mistform if reverse => {
                self.magic.arcane.dizzy_until = now + r.mist.dizzy;
                self.add_wound(Location::Body, Severity::Light, events);
            }
            Mistform => {
                self.magic.arcane.mist_until = now + value(r.mist.turns, power) * mult;
                self.magic.arcane.warned = false;
                self.in_pit = None;
                for actor in &mut self.actors {
                    actor.grabbing = false;
                }
            }
            WizardLightOrb if reverse => {
                self.magic.arcane.orb_until = 0;
                self.sorcery.dark_until = self.sorcery.dark_until.max(now + r.orb.backlash);
            }
            WizardLightOrb => self.magic.arcane.orb_until = now + value(r.orb.turns, power) * mult,
            PhantomFootsteps if reverse => self.make_noise(
                here,
                r.steps.backlash,
                Sound::WraithShriek,
                ActorId::PLAYER,
                true,
                events,
            ),
            PhantomFootsteps => {
                let toward = if power == Power::Critical {
                    a.to.or_else(|| {
                        Dir8::toward(here, a.at).map(|d| {
                            let (x, y) = d.delta();
                            a.at.offset(x * r.steps.stride, y * r.steps.stride)
                        })
                    })
                } else {
                    None
                };
                self.magic.arcane.footsteps = Some(Footsteps {
                    at: a.at,
                    until: now + r.steps.turns * mult,
                    next: now + 1,
                    toward,
                });
                self.make_noise(
                    a.at,
                    r.steps.noise,
                    Sound::Step,
                    ActorId::PLAYER,
                    true,
                    events,
                );
            }
            BlackFire if reverse => {
                self.add_wound(Location::Body, Severity::Serious, events);
                self.sorcery.dark_until = self.sorcery.dark_until.max(now + r.black.backlash);
            }
            BlackFire => self.black_fire(a.at, power, degrees, events),
            ChainLightning => self.lightning(a.at, power, events),
            WallOfForce => self.place_wall(a, power, events),
            Telekinesis => self.telekinesis(a, power, events),
            _ => {}
        }
    }
}

enum HandTarget {
    Loose(ItemId),
    Trap(usize),
    Lever(StructureId, usize),
    Slab(StructureId),
    Lid(StructureId),
}

fn multiplier(power: Power) -> i32 {
    if power == Power::Doubled {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActorKind, Background, Tile, TrapKind};
    use Spell::*;

    fn scene(rows: &[&str]) -> World {
        let mut w = World::from_rows(rows, Background::Mage, 833);
        w.magic.arcane.orb_until = w.turn() + rules().orb.turns.0;
        w.refresh_sight();
        w
    }
    fn cast(w: &mut World, s: Spell, a: Aim, power: Power) -> Vec<Event> {
        w.arcane_valid(s, a).unwrap();
        let mut events = Vec::new();
        w.arcane_cast(s, a, power, 1, &mut events);
        w.refresh_sight();
        events
    }

    #[test]
    fn gust_cone_has_three_ranks_pushes_once_scatters_goods_and_breaks_urns() {
        let w = scene(&[
            ".........",
            ".........",
            ".........",
            ".........",
            "....@....",
            ".........",
            ".........",
            ".........",
            ".........",
        ]);
        let here = w.player().pos;
        for d in Dir8::ALL {
            let (x, y) = d.delta();
            let tiles = w.arcane_area(WindBlow, Aim::new(here.offset(x, y)));
            assert_eq!(tiles.len(), 9);
            assert_eq!(tiles.into_iter().collect::<HashSet<_>>().len(), 9);
        }
        let mut w = scene(&["........", "..U.....", "@s.#....", "........", "........"]);
        let here = w.player().pos;
        let id = w.find(ActorKind::Shambler);
        w.actor_mut(id).grabbing = true;
        w.actor_mut(id).extra_hits = 5;
        let at = here.offset(1, 0);
        let item = w
            .spawn_item(ItemKind::Dagger, ItemLocation::Ground(at))
            .unwrap();
        let urn = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Urn)
            .unwrap()
            .0;
        let before = w.actor(id).next_time;
        cast(&mut w, WindBlow, Aim::new(at), Power::Normal);
        assert!(w.structure(urn).gone);
        assert!(!w.actor(id).grabbing);
        assert_eq!(w.actor(id).pos, at.offset(1, 0));
        assert_eq!(w.item(item).location, ItemLocation::Ground(at.offset(1, 0)));
        assert!(w.actor(id).hits_taken > 0);
        assert!(w.actor(id).next_time >= before + TURN);
    }

    #[test]
    fn fire_hands_reaches_three_tiles_stops_at_doors_and_respects_water() {
        let mut w = scene(&[".........", ".@.......", "........."]);
        let here = w.player().pos;
        let at = here.offset(1, 0);
        let aim = Aim::new(at);
        let item = w
            .spawn_item(ItemKind::ArcaneSpellbook, ItemLocation::Ground(at))
            .unwrap();
        let far = w
            .spawn_item(ItemKind::Bandage, ItemLocation::Ground(at.offset(3, 0)))
            .unwrap();
        w.splash(at.offset(2, 0), Liquid::Oil, &mut vec![]);
        assert_eq!(
            w.arcane_area(FireHands, aim),
            vec![at, at.offset(1, 0), at.offset(2, 0)]
        );
        cast(&mut w, FireHands, aim, Power::Critical);
        assert_eq!(w.item(item).location, ItemLocation::Gone);
        assert_ne!(w.item(far).location, ItemLocation::Gone);
        assert!(w.burning(at.offset(2, 0)));
        w.splash(at, Liquid::Water, &mut vec![]);
        assert!(!w.burning(at));
        cast(&mut w, FireHands, aim, Power::Critical);
        assert!(!w.burning(at));
        let w = scene(&[".@.+...."]);
        assert_eq!(
            w.arcane_area(FireHands, Aim::new(w.player().pos.offset(1, 0)))
                .len(),
            2
        );
    }

    #[test]
    fn three_hits_consume_the_shield_misses_and_other_wounds_do_not() {
        let mut w = scene(&[".....", ".@s..", "....."]);
        let id = w.find(ActorKind::Shambler);
        let aim = Aim::new(w.player().pos);
        cast(&mut w, SpellShield, aim, Power::Normal);
        w.add_wound(Location::Body, Severity::Light, &mut vec![]);
        let wounds = w.player().health.wound_points();
        assert_eq!(w.arcane().shield, 3);
        // Force a miss between two successful attacks. This also covers
        // critical blows and verifies that the grab itself is prevented.
        for (face, left) in [(6, 2), (1, 2), (6, 1), (6, 0)] {
            let seed = (0..4096)
                .find(|&seed| {
                    let mut rng = crate::rng::Rng::new(seed);
                    (rng.range(1, 6), rng.range(1, 6)) == (face, face)
                })
                .unwrap();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.creature_attack(id, true, &mut events);
            let hit = events.iter().find_map(|e| match e {
                Event::Attack(a) => Some(a.hit),
                _ => None,
            });
            assert_eq!(hit, Some(face == 6));
            assert_eq!(w.arcane().shield, left);
            assert_eq!(w.player().health.wound_points(), wounds);
            assert!(!w.actor(id).grabbing);
        }
        assert_eq!(w.arcane().shield, 0);
        assert!(!w.arcane_deflect(&mut vec![]));
        cast(&mut w, SpellShield, aim, Power::Critical);
        cast(&mut w, SpellShield, aim, Power::Normal);
        assert_eq!(w.arcane().shield, 3);
    }

    #[test]
    fn mist_slips_through_actors_and_a_locked_door_and_reforms_on_floor() {
        let mut w = scene(&["#######", "#@s+..#", "#######"]);
        let here = w.player().pos;
        let d = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Door)
            .unwrap()
            .0;
        w.structures[d.0 as usize].locked = true;
        let id = w.find(ActorKind::Shambler);
        w.actor_mut(id).grabbing = true;
        let mut events = Vec::new();
        cast(&mut w, Mistform, Aim::new(here), Power::Normal);
        assert_eq!(w.arcane().mist_until - w.turn(), 30);
        assert!(!w.actor(id).grabbing);
        assert_eq!(w.mist_action(Action::Guard, &mut events), Some(cost::FREE));
        assert_eq!(
            w.mist_action(Action::Move(Dir8::N), &mut events),
            Some(cost::FREE)
        );
        w.mist_action(Action::Move(Dir8::E), &mut events);
        assert_eq!(w.player().pos, here.offset(2, 0));
        assert_eq!(w.structure(d).state, OpenState::Closed);
        assert!(w.structure(d).locked);
        w.time += 30 * TURN;
        w.arcane_turn(&mut events);
        assert!(!w.mistform());
        assert_eq!(w.player().pos, here.offset(3, 0));
    }

    #[test]
    fn mist_crosses_mundane_barrows_both_ways_without_opening_them() {
        for kind in [
            StructureKind::BuriedEntrance,
            StructureKind::Capstone,
            StructureKind::DeepSeal,
        ] {
            let mut w = scene(&[".....", ".@...", "....."]);
            let at = w.player().pos.offset(1, 0);
            let up = GridPos::new(0, at.x, at.y);
            w.levels[1].set_tile(at.x, at.y, Tile::StairsUp);
            w.levels[0].set_tile(up.x, up.y, Tile::Mound(crate::tile::MOUND_ENTRANCE));
            let lid = w.spawn_structure(kind, up);
            let here = w.player().pos;
            cast(&mut w, Mistform, Aim::new(here), Power::Critical);
            w.perform(Action::Move(Dir8::E));
            if kind == StructureKind::DeepSeal {
                assert_eq!(w.player().pos, here);
            } else {
                assert_eq!(w.player().pos, up);
                w.perform(Action::TakeStair);
                assert_eq!(w.player().pos, at);
            }
            assert_eq!(w.structure(lid).state, OpenState::Closed);
        }
    }

    #[test]
    fn orb_follows_for_320_turns_and_footsteps_draw_attention_until_they_expire() {
        let mut w = World::from_rows(
            &["..............", ".@....s.......", ".............."],
            Background::Mage,
            7,
        );
        let here = w.player().pos;
        let at = here.offset(4, 0);
        assert!(!w.is_visible(at));
        cast(&mut w, WizardLightOrb, Aim::new(here), Power::Normal);
        assert!(w.is_visible(at));
        w.player_mut().pos = here.offset(1, 0);
        let mut origin = None;
        w.cast_lights(|_, s| origin = Some(s.pos));
        assert_eq!(origin, Some(w.player().pos));
        let events = cast(&mut w, PhantomFootsteps, Aim::new(at), Power::Normal);
        assert!(events
            .iter()
            .any(|e| matches!(e,Event::Sound{sound:Sound::Step,at:p} if *p==at)));
        assert_eq!(
            w.actor(w.find(ActorKind::Shambler)).mind.state,
            crate::State::Investigating
        );
        w.time += 10 * TURN;
        w.arcane_turn(&mut vec![]);
        assert!(w.arcane().footsteps.is_none());
        w.time += 309 * TURN;
        assert_eq!(w.orb_radius(), Some(5));
        w.time += TURN;
        w.arcane_turn(&mut vec![]);
        assert_eq!(w.orb_radius(), None);
    }

    #[test]
    fn black_fire_intercepts_and_darkens_the_impact_then_light_returns() {
        let mut w = scene(&["..........", ".@..r..s..", ".........."]);
        let first = w.find(ActorKind::RatPack);
        let second = w.find(ActorKind::Shambler);
        let at = w.actor(first).pos;
        let aim = Aim::new(w.actor(second).pos);
        assert_eq!(w.black_fire_target(aim.at), Some(first));
        cast(&mut w, BlackFire, aim, Power::Critical);
        assert!(!w.actor(first).alive);
        assert_eq!(w.actor(second).hits_taken, 0);
        assert_eq!(w.sight().brightness(at), 0);
        w.time += rules().black.darkness * TURN;
        w.arcane_turn(&mut vec![]);
        w.refresh_sight();
        assert!(w.sight().brightness(at) > 0);
    }

    #[test]
    fn lightning_jumps_once_per_body_conducts_to_the_caster_and_stops_at_a_door() {
        let mut w = scene(&["............", ".@.s.b.+s...", "............"]);
        let here = w.player().pos;
        let target = here.offset(2, 0);
        let first = w.actor_at(target).unwrap();
        let second = w.actor_at(target.offset(2, 0)).unwrap();
        w.splash(here.offset(1, 0), Liquid::Water, &mut vec![]);
        let chain = w.chain_targets(target, Power::Normal);
        assert_eq!(chain.len(), 3);
        assert_eq!(chain[0].0, first);
        assert_eq!(chain[1].0, second);
        assert_eq!(chain[2], (ActorId::PLAYER, rules().lightning.water_damage));
        cast(&mut w, ChainLightning, Aim::new(target), Power::Normal);
        assert!(w.actor(first).hits_taken > 0 && w.actor(second).hits_taken > 0);
    }

    #[test]
    fn force_wall_blocks_motion_but_keeps_sight_and_a_dismissible_save() {
        let mut w = scene(&[
            ".........",
            ".........",
            ".@...s...",
            ".........",
            ".........",
        ]);
        let here = w.player().pos;
        let at = here.offset(2, 0);
        let target = here.offset(4, 0);
        let aim = Aim {
            at,
            to: None,
            option: 1,
        };
        let area = w.arcane_effect_area(WallOfForce, aim, Power::Critical);
        cast(&mut w, WallOfForce, aim, Power::Critical);
        assert_eq!(area, w.arcane().wall);
        assert_eq!(w.arcane().wall.len(), 5);
        let haunt = here.offset(3, 0);
        let spirit = w.spawn_actor(ActorKind::Wraith, haunt).unwrap();
        w.drift(spirit, here, &mut vec![]);
        assert_eq!(w.actor(spirit).pos, haunt);
        assert!(!w.is_passable(at) && w.is_visible(target));
        assert!(w.barrier_between(here, target));
        assert_eq!(
            w.arcane_area(FireHands, Aim::new(target)),
            vec![here.offset(1, 0)]
        );
        assert!(w.arcane_valid(ChainLightning, Aim::new(target)).is_err());
        let bytes = postcard::to_allocvec(w.arcane()).unwrap();
        assert_eq!(&postcard::from_bytes::<Arcane>(&bytes).unwrap(), w.arcane());
        w.dismiss_arcane(WallOfForce, &mut vec![]);
        assert!(w.is_passable(at));
        cast(&mut w, WallOfForce, aim, Power::Reversed);
        w.dismiss_arcane(WallOfForce, &mut vec![]);
        assert!(!w.arcane().wall.is_empty());
        w.time += rules().wall.lock * TURN;
        w.dismiss_arcane(WallOfForce, &mut vec![]);
        assert!(w.arcane().wall.is_empty());
    }

    #[test]
    fn force_wall_bars_the_far_end_of_a_stair() {
        let mut w = scene(&[".....", ".@...", "....."]);
        let stair = w.player().pos.offset(1, 0);
        let arrival = GridPos::new(0, stair.x, stair.y);
        w.levels[1].set_tile(stair.x, stair.y, Tile::StairsUp);
        w.levels[0].set_tile(arrival.x, arrival.y, Tile::StairsDown);
        w.magic.arcane.wall = vec![arrival];
        w.magic.arcane.wall_until = w.turn() + rules().wall.turns.0;
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, stair);
        w.perform(Action::DismissArcane(WallOfForce));
        w.perform(Action::TakeStair);
        assert_eq!(w.player().pos, arrival);
    }

    #[test]
    fn telekinesis_moves_items_shatters_vessels_and_opens_only_unlocked_doors() {
        let mut w = scene(&[".........", ".@...+...", "........."]);
        let at = w.player().pos.offset(2, 0);
        let item = w
            .spawn_item(ItemKind::Dagger, ItemLocation::Ground(at))
            .unwrap();
        cast(&mut w, Telekinesis, Aim::new(at), Power::Normal);
        assert!(w.carried_items().contains(&item));
        let flask = w
            .spawn_item(ItemKind::OilFlask, ItemLocation::Ground(at))
            .unwrap();
        let target = at.offset(1, 0);
        let aim = Aim {
            at,
            to: Some(target),
            option: 0,
        };
        cast(&mut w, Telekinesis, aim, Power::Normal);
        assert_eq!(w.item(flask).location, ItemLocation::Gone);
        assert_eq!(w.liquid_at(target), Some(Liquid::Oil));
        let door = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Door)
            .unwrap()
            .0;
        let aim = Aim::new(w.structure(door).pos);
        w.structures[door.0 as usize].locked = true;
        assert!(w.arcane_valid(Telekinesis, aim).is_err());
        w.structures[door.0 as usize].locked = false;
        let trap = w.attach_trap(TrapKind::Crossbow, door, 1);
        cast(&mut w, Telekinesis, aim, Power::Normal);
        assert_eq!(w.structure(door).state, OpenState::Open);
        assert!(w.traps()[trap].sprung);
        assert_eq!(w.player().health.wound_points(), 0);
    }
}
