//! Spilled liquids live in a field. Amphoras travel with the rest of the
//! player's goods and store their contents in the item's existing fuel slot.
//! Keep blood memories as observations, never a link to a mutable actor.
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::ActorId;
use crate::brew::{recipes, Patch};
use crate::entity::{Item, ItemId, ItemKind, ItemLocation, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rite::RiteRow;
use crate::tile::Tile;
use crate::world::{Event, World};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    fresh: u64,
    wet: u64,
    drying: u64,
    dried: u64,
    fresh_bonus: i32,
    pool_bonus: i32,
    drying_penalty: i32,
    dried_penalty: i32,
    exhausted: u64,
    memory: u64,
    water_turns: u64,
    spatter_min: usize,
    spatter_max: usize,
    shatter_noise: i32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules =
            ron::from_str(include_str!("../../../data/liquids.ron")).expect("data/liquids.ron");
        assert!(r.fresh < r.wet && r.wet < r.drying && r.drying < r.dried);
        assert!(
            r.spatter_min > 0 && r.spatter_min <= r.spatter_max && r.spatter_max <= Dir8::ALL.len()
        );
        assert!(r.memory > 0 && r.water_turns > 0 && r.exhausted > 0);
        r
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    amphoras: Vec<String>,
    fill: String,
    pour: String,
    throw: String,
    filled: String,
    poured: String,
    broken: String,
    shattered_urn: String,
    oil_flare: String,
    fire_cause: String,
    need_water: String,
    need_oil: String,
    need_blood: String,
    keep: String,
    fill_price: String,
    break_price: String,
    aim: String,
    tip: String,
    missing: String,
    already_full: String,
    empty: String,
    ages: Vec<String>,
    blood: String,
    source: String,
    attacker: String,
    steps: String,
    no_memory: String,
    directions: Vec<String>,
}

/// What is said of a throw that cannot be made; {reach} is still to fill.
pub(crate) fn aim_words() -> &'static str {
    &words().aim
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let t: Words = ron::from_str(include_str!("../../../data/text/liquids.ron"))
            .expect("data/text/liquids.ron");
        assert_eq!(t.amphoras.len(), Liquid::ALL.len());
        assert_eq!(t.directions.len(), Dir8::ALL.len());
        assert_eq!(t.ages.len(), 5);
        t
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Liquid {
    Water = 1,
    Oil,
    Blood,
}

impl Liquid {
    const ALL: [Self; 3] = [Self::Water, Self::Oil, Self::Blood];

    pub fn in_amphora(item: &Item) -> Option<Self> {
        (item.kind == ItemKind::Amphora)
            .then(|| {
                Self::ALL
                    .into_iter()
                    .find(|l| *l as u32 == item.liquid_tag())
            })
            .flatten()
    }

    pub fn amphora_name(self) -> String {
        words().amphoras[self as usize - 1].clone()
    }

    fn requirement(self) -> &'static str {
        match self {
            Self::Water => &words().need_water,
            Self::Oil => &words().need_oil,
            Self::Blood => &words().need_blood,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LiquidAction {
    Fill(ItemId, Liquid),
    Pour(ItemId),
    Throw(ItemId, GridPos),
    /// From the first vessel into the second (`elven.rs`).
    Decant(ItemId, ItemId),
    /// A skin that held blood, at the well.
    Wash(ItemId),
}

impl LiquidAction {
    pub fn needs_aim(self) -> bool {
        matches!(self, Self::Throw(..))
    }

    pub fn aimed(self, at: GridPos) -> Self {
        match self {
            Self::Throw(id, _) => Self::Throw(id, at),
            _ => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Liquids {
    spills: Vec<Spill>,
    fires: Vec<Patch>,
    exhausted: Vec<(GridPos, u32, u64)>,
    steps: Vec<(u64, ActorId, Dir8)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spill {
    pub at: GridPos,
    pub liquid: Liquid,
    pub born: u64,
    pub large: bool,
    memory: Option<Memory>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Memory {
    victim: String,
    attacker: Option<(String, Dir8)>,
    steps: Vec<Dir8>,
    older: Vec<Dir8>,
}

fn compass(dir: Dir8) -> &'static str {
    &words().directions[Dir8::ALL.iter().position(|d| *d == dir).unwrap()]
}

impl Spill {
    fn blood_age(&self, now: u64) -> usize {
        let r = rules();
        let age = now.saturating_sub(self.born);
        [r.fresh, r.wet, r.drying, r.dried].partition_point(|end| *end < age)
    }
}

impl World {
    pub fn spills(&self) -> &[Spill] {
        &self.magic.liquids.spills
    }

    /// Unlike the three-by-three patches from fire pots, these burn a
    /// single cell. Both use the same light, AI and damage rules.
    pub fn small_fires(&self) -> &[Patch] {
        &self.magic.liquids.fires
    }

    pub fn amphora_contents(&self, id: ItemId) -> Option<Liquid> {
        Liquid::in_amphora(self.items.get(id.0 as usize)?)
    }

    pub(crate) fn standing_water(&self, at: GridPos) -> bool {
        self.levels.get(at.level).is_some_and(|level| {
            matches!(
                level.tile(at.x, at.y),
                Tile::Water { .. } | Tile::Bog { .. }
            )
        })
    }

    pub fn liquid_at(&self, at: GridPos) -> Option<Liquid> {
        if self.standing_water(at) {
            return Some(Liquid::Water);
        }
        let s = self.spills().iter().find(|s| s.at == at)?;
        if s.liquid == Liquid::Water && self.turn().saturating_sub(s.born) >= rules().water_turns {
            return None;
        }
        Some(s.liquid)
    }

    pub fn wet(&self, at: GridPos) -> bool {
        self.liquid_at(at) == Some(Liquid::Water)
    }

    /// Liquids do not pass through closed doors, force walls or a
    /// diagonal gap between two solid corners.
    fn reaches_spill(&self, origin: GridPos, at: GridPos) -> bool {
        self.is_passable(at)
            && (origin.x == at.x
                || origin.y == at.y
                || self.is_passable(GridPos::new(at.level, origin.x, at.y))
                || self.is_passable(GridPos::new(at.level, at.x, origin.y)))
    }

    /// Footprint used by both the aiming preview and actual spills.
    pub fn splash_cells(&self, at: GridPos) -> Vec<GridPos> {
        if !self.is_passable(at) {
            return Vec::new();
        }
        let mut cells = vec![at];
        for (dx, dy) in Dir8::ALL.map(Dir8::delta) {
            let other = at.offset(dx, dy);
            if self.reaches_spill(at, other) {
                cells.push(other);
            }
        }
        cells
    }

    /// One exposed layer per cell. Water washes away blood and oil.
    /// Oil floats over blood and flames consume both.
    fn lay_spill(&mut self, at: GridPos, liquid: Liquid, large: bool, memory: Option<Memory>) {
        if self.standing_water(at) {
            return;
        }
        let previous = self.liquid_at(at);
        if (previous == Some(Liquid::Water) && liquid != Liquid::Water)
            || (liquid == Liquid::Blood && (previous == Some(Liquid::Oil) || self.burning(at)))
        {
            return;
        }
        let born = self.turn();
        let next = Spill {
            at,
            liquid,
            born,
            large,
            memory,
        };
        let spills = &mut self.magic.liquids.spills;
        if let Some(s) = spills.iter_mut().find(|s| s.at == at) {
            *s = next;
        } else {
            spills.push(next);
        }
    }

    /// Oil over one tile of floor, out of a trap.
    pub(crate) fn lay_oil(&mut self, at: GridPos) {
        self.lay_spill(at, Liquid::Oil, false, None);
    }

    pub fn splash(&mut self, at: GridPos, liquid: Liquid, events: &mut Vec<Event>) {
        let cells = self.splash_cells(at);
        for &p in &cells {
            if liquid == Liquid::Water {
                self.extinguish_at(p);
            }
            // Only a wound can make a pool deep enough to scoop up.
            self.lay_spill(p, liquid, false, None);
        }
        if liquid == Liquid::Oil {
            for p in cells {
                if self.liquid_at(p) == Some(Liquid::Oil)
                    && (self.burning(p) || self.splash_cells(p).iter().any(|q| self.burning(*q)))
                {
                    self.ignite_at(p, recipes().fire_turns, events);
                }
            }
        }
    }

    /// A cupful poured out in one place: as deep as a pool from a wound.
    pub(crate) fn pool_of_blood(&mut self, at: GridPos) {
        self.lay_spill(at, Liquid::Blood, true, None);
    }

    fn blood_stain(&self, at: GridPos) -> Option<&Spill> {
        self.spills()
            .iter()
            .find(|s| s.at == at && s.liquid == Liquid::Blood && !self.standing_water(at))
    }

    pub fn blood_bonus(&self, at: GridPos) -> Option<i32> {
        let stain = self.blood_stain(at)?;
        let now = self.turn();
        if self
            .magic
            .liquids
            .exhausted
            .iter()
            .any(|(centre, radius, until)| {
                *until > now && centre.level == at.level && centre.distance(at) <= *radius
            })
        {
            return None;
        }
        let r = rules();
        match stain.blood_age(now) {
            0 => Some(if let Some(elven) = self.elven_pool(at, stain.born) {
                elven
            } else if stain.large {
                r.pool_bonus
            } else {
                r.fresh_bonus
            }),
            1 => Some(0),
            2 => Some(-r.drying_penalty),
            3 => Some(-r.dried_penalty),
            _ => None,
        }
    }

    pub fn blood_memory(&self, at: GridPos) -> Option<String> {
        self.read_blood(at, false)
    }

    pub(crate) fn read_blood(&self, at: GridPos, critical: bool) -> Option<String> {
        let stain = self.blood_stain(at)?;
        let t = words();
        let mut parts = vec![t
            .blood
            .replace("{age}", &t.ages[stain.blood_age(self.turn())])];
        if let Some(memory) = &stain.memory {
            parts.push(t.source.replace("{victim}", &memory.victim));
            if let Some((source, dir)) = &memory.attacker {
                parts.push(
                    t.attacker
                        .replace("{source}", source)
                        .replace("{direction}", compass(*dir)),
                );
            }
            let older = if critical {
                memory.older.as_slice()
            } else {
                &[]
            };
            if !memory.steps.is_empty() || !older.is_empty() {
                let route = older
                    .iter()
                    .chain(&memory.steps)
                    .copied()
                    .map(compass)
                    .collect::<Vec<_>>()
                    .join(", ");
                parts.push(t.steps.replace("{direction}", &route));
            }
        } else {
            parts.push(t.no_memory.clone());
        }
        Some(parts.join(" "))
    }

    pub fn consume_blood(&mut self, at: GridPos) {
        self.magic
            .liquids
            .spills
            .retain(|s| s.at != at || s.liquid != Liquid::Blood);
    }

    /// Exhaust the area too, so new blood shed by the blast cannot be
    /// used to trigger another eruption immediately.
    pub fn exhaust_blood(&mut self, at: GridPos, radius: u32) {
        let until = self.turn() + rules().exhausted;
        self.magic.liquids.exhausted.push((at, radius, until));
    }

    fn witness_name(&self, id: ActorId) -> String {
        let name = &self.actor(id).name;
        if name.is_empty() {
            self.actor_name(id).to_owned()
        } else {
            name.clone()
        }
    }

    pub fn spill_actor_wound(&mut self, id: ActorId, severe: bool, events: &[Event]) {
        let actor = self.actor(id);
        if id != ActorId::PLAYER
            && !actor
                .kind
                .stats()
                .is_some_and(|s| s.family.is_flesh() && !s.traits.spirit && !s.traits.stone)
        {
            return;
        }
        let now = self.turn();
        let at = actor.pos;
        let mut steps = Vec::new();
        let mut older = Vec::new();
        for &(when, who, dir) in &self.magic.liquids.steps {
            if who != id {
                continue;
            }
            let age = now.saturating_sub(when);
            if age < rules().memory {
                steps.push(dir);
            } else if age < rules().memory * 2 {
                older.push(dir);
            }
        }
        let mut attacker = None;
        for event in events.iter() {
            match event {
                Event::ActorMoved { actor, from, to } if *actor == id => {
                    steps.extend(Dir8::toward(*from, *to))
                }
                Event::Strike(s) if s.defender.id == id => {
                    attacker = Dir8::toward(s.defender.at, s.attacker.at)
                        .map(|dir| (self.witness_name(s.attacker.id), dir));
                }
                _ => {}
            }
        }
        let memory = Memory {
            victim: self.witness_name(id),
            attacker,
            steps,
            older,
        };
        self.spatter(at, severe, Some(memory));
    }

    pub fn spill_wound(&mut self, at: GridPos, severe: bool, events: &[Event]) {
        if let Some(id) = self.actor_at(at) {
            self.spill_actor_wound(id, severe, events);
        } else {
            self.spatter(at, severe, None);
        }
    }

    fn spatter(&mut self, at: GridPos, severe: bool, memory: Option<Memory>) {
        let mut cells = self.splash_cells(at);
        if cells.is_empty() {
            return;
        }
        self.lay_spill(at, Liquid::Blood, severe, memory.clone());
        if cells.len() == 1 {
            return;
        }
        // Vary the fan without advancing existing combat dice.
        let seed = self.turn() as usize + at.x as usize + at.y as usize;
        let r = rules();
        let n = if severe {
            r.spatter_min + seed % (1 + r.spatter_max - r.spatter_min)
        } else {
            r.spatter_min
        };
        let exits = cells.len() - 1;
        cells[1..].rotate_left(seed % exits);
        for p in cells.into_iter().skip(1).take(n) {
            self.lay_spill(p, Liquid::Blood, false, memory.clone());
        }
    }

    pub(crate) fn liquid_turn(&mut self, events: &[Event]) {
        let now = self.turn();
        let r = rules();
        // A night at camp advances the clock without a combat round.
        // Spent fires must not illuminate a return trip to the field.
        if self.at_camp() {
            self.expire_small_fires(now);
            self.brew.fires.retain(|f| f.until > now);
        }
        let state = &mut self.magic.liquids;
        state
            .spills
            .retain(|s| s.liquid != Liquid::Water || now.saturating_sub(s.born) < r.water_turns);
        state.exhausted.retain(|(_, _, until)| *until > now);
        state
            .steps
            .retain(|(when, _, _)| now.saturating_sub(*when) < r.memory * 2);
        for event in events {
            if let Event::ActorMoved { actor, from, to } = event {
                if let Some(dir) = Dir8::toward(*from, *to) {
                    state.steps.push((now, *actor, dir));
                }
            }
        }
    }
}

// ---- Fire --------------------------------------------------------------

pub(crate) fn fire_cause() -> &'static str {
    &words().fire_cause
}

impl World {
    /// A small fire can be rekindled but cannot deal its damage twice.
    fn keep_flame(&mut self, pos: GridPos, until: u64) {
        if self
            .fires()
            .iter()
            .any(|f| f.pos.is_adjacent(pos) && f.until >= until)
        {
            return;
        }
        let fires = &mut self.magic.liquids.fires;
        if let Some(f) = fires.iter_mut().find(|f| f.pos == pos) {
            f.until = f.until.max(until);
        } else {
            fires.push(Patch { pos, until });
        }
    }

    /// Keep a whole fire pot as one light and one patch whenever possible.
    /// If one cell is doused, only the other cells continue to burn.
    pub fn extinguish_at(&mut self, at: GridPos) {
        if !self.burning(at) {
            return;
        }
        self.magic.liquids.fires.retain(|f| f.pos != at);
        for i in (0..self.brew.fires.len()).rev() {
            if self.brew.fires[i].pos.is_adjacent(at) {
                let f = self.brew.fires.remove(i);
                for p in self.splash_cells(f.pos) {
                    if p != at && !self.wet(p) {
                        self.keep_flame(p, f.until);
                    }
                }
            }
        }
        self.refresh_sight();
    }

    /// A fire pot covers the neighbouring floor unless stopped by a
    /// wet tile or barrier. The original intact case still uses one patch.
    pub(crate) fn land_firepot(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let until = self.turn() + recipes().fire_turns;
        let mut cells = self.splash_cells(at);
        cells.retain(|p| !self.wet(*p));
        if cells.contains(&at)
            && Dir8::ALL.into_iter().all(|d| {
                let (dx, dy) = d.delta();
                let p = at.offset(dx, dy);
                self.blocks_way(p) || cells.contains(&p)
            })
        {
            self.brew.fires.push(Patch { pos: at, until });
        }
        self.ignite_cells(cells, until, events);
    }

    pub fn ignite_at(&mut self, at: GridPos, turns: u64, events: &mut Vec<Event>) {
        if turns == 0 || !self.is_passable(at) || self.wet(at) {
            return;
        }
        self.ignite_cells(vec![at], self.turn() + turns, events);
        self.refresh_sight();
    }

    fn ignite_cells(&mut self, mut cells: Vec<GridPos>, until: u64, events: &mut Vec<Event>) {
        let oil_until = self.turn() + recipes().fire_turns;
        let mut flare = false;
        let mut next = 0;
        while next < cells.len() {
            let p = cells[next];
            next += 1;
            let oil = self.liquid_at(p) == Some(Liquid::Oil);
            flare |= oil;
            self.magic.liquids.spills.retain(|s| s.at != p);
            self.molds.retain(|m| *m != p);
            self.keep_flame(p, if oil { oil_until.max(until) } else { until });
            for q in self.splash_cells(p) {
                if self.liquid_at(q) == Some(Liquid::Oil) && !cells.contains(&q) {
                    cells.push(q);
                }
            }
        }
        if flare {
            events.push(Event::Message(words().oil_flare.clone()));
        }
    }

    pub(crate) fn expire_small_fires(&mut self, now: u64) {
        self.magic.liquids.fires.retain(|f| f.until > now);
    }
}

// ---- Vessels -----------------------------------------------------------

#[derive(Clone, Copy)]
enum Supply {
    StandingWater,
    Skin(ItemId),
    Flask(ItemId),
    Pool(GridPos),
}

impl World {
    /// Equip the schools practice encounter. The script still fills and
    /// throws the vessel, aims and reads the scroll through ordinary input.
    pub fn qa_school_supplies(&mut self) -> Option<()> {
        let bag = self.player_bag()?;
        for (i, _, _) in self.container(bag).items() {
            if self.item(i).kind != ItemKind::OilFlask {
                self.destroy_item(i);
            }
        }
        let into = ItemLocation::Container(bag);
        self.spawn_item(ItemKind::Amphora, into)?;
        self.spawn_item(ItemKind::ArcaneSpellbook, into)?;
        let scroll = self.spawn_item(ItemKind::SpellScroll, into)?;
        self.items[scroll.0 as usize].fuel = crate::spells::Spell::FireHands as u32;
        Some(())
    }

    /// A spell or a violent impact may smash pottery where the looter
    /// cannot reach it. Never take anything from an unopened container.
    pub fn shatter_at(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let Some(cell) = self.levels.get(at.level).and_then(|l| l.cell(at.x, at.y)) else {
            return;
        };
        let items = cell.items.clone();
        let structures = cell.structures.clone();
        for id in structures {
            if !self.structure(id).gone && self.structure(id).kind == StructureKind::Urn {
                self.shatter_urn(id, &words().shattered_urn, events);
            }
        }
        for id in items {
            match self.item(id).kind {
                ItemKind::Amphora | ItemKind::OilFlask => self.shatter_amphora(id, at, events),
                ItemKind::Urn => self.break_carried_urn(id, at, events),
                _ => {}
            }
        }
    }

    pub fn shatter_amphora(&mut self, id: ItemId, at: GridPos, events: &mut Vec<Event>) {
        let Some(item) = self.items.get(id.0 as usize) else {
            return;
        };
        if !matches!(item.kind, ItemKind::Amphora | ItemKind::OilFlask)
            || item.location == ItemLocation::Gone
        {
            return;
        }
        let liquid = if item.kind == ItemKind::OilFlask {
            Some(Liquid::Oil)
        } else {
            Liquid::in_amphora(item)
        };
        let name = item.display_name();
        self.items[id.0 as usize].set_liquid_tag(0);
        self.destroy_item(id);
        events.push(Event::Message(words().broken.replace("{vessel}", &name)));
        self.make_noise(
            at,
            rules().shatter_noise,
            Sound::PotBreak,
            ActorId::PLAYER,
            true,
            events,
        );
        if let Some(liquid) = liquid {
            self.splash(at, liquid, events);
        }
    }

    fn supply(&self, liquid: Liquid, carried: &[ItemId]) -> Option<Supply> {
        match liquid {
            Liquid::Water if self.at_camp() || self.water_at_hand() => Some(Supply::StandingWater),
            Liquid::Water => carried
                .iter()
                .copied()
                .find(|id| self.item(*id).kind == ItemKind::Waterskin && self.item(*id).fuel > 0)
                .map(Supply::Skin),
            Liquid::Oil => carried
                .iter()
                .copied()
                .find(|id| self.item(*id).kind == ItemKind::OilFlask)
                .map(Supply::Flask),
            Liquid::Blood => {
                let here = self.player().pos;
                self.spills()
                    .iter()
                    .filter(|s| {
                        s.large
                            && s.liquid == Liquid::Blood
                            && s.at.is_adjacent(here)
                            && self.reaches_spill(here, s.at)
                            && self.blood_bonus(s.at).is_some_and(|bonus| bonus >= 0)
                    })
                    .min_by_key(|s| s.at.distance(here))
                    .map(|s| Supply::Pool(s.at))
            }
        }
    }

    fn aim_note() -> String {
        words()
            .aim
            .replace("{reach}", &recipes().throw_reach.to_string())
    }

    /// A valid landing spot needs an unobstructed path from the thrower.
    pub fn can_throw_amphora(&self, at: GridPos) -> bool {
        self.can_throw_to(at, recipes().throw_reach)
    }

    pub(crate) fn can_throw_to(&self, at: GridPos, reach: u32) -> bool {
        let here = self.player().pos;
        if here.level != at.level
            || !self.is_passable(at)
            || here.distance(at) > reach
            || !self.is_visible(at)
        {
            return false;
        }
        if here == at {
            return true;
        }
        let mut previous = here;
        for (x, y) in crate::path::line_between((here.x, here.y), (at.x, at.y)) {
            let step = GridPos::new(here.level, x, y);
            if self.blocks_sight(step) || !self.reaches_spill(previous, step) {
                return false;
            }
            previous = step;
        }
        self.reaches_spill(previous, at)
    }

    pub fn liquid_rows(&self) -> Vec<RiteRow> {
        let mut rows = Vec::new();
        let carried = self.carried_items();
        let t = words();
        for &id in &carried {
            let item = self.item(id);
            if item.kind != ItemKind::Amphora {
                continue;
            }
            let name = item.display_name();
            if self.amphora_contents(id).is_some() {
                rows.push(RiteRow {
                    label: t.pour.replace("{vessel}", &name),
                    price: t.keep.clone(),
                    note: t.tip.clone(),
                    live: true,
                    act: Action::Liquid(LiquidAction::Pour(id)),
                });
            } else if !item.eternal() {
                for liquid in Liquid::ALL {
                    rows.push(RiteRow {
                        label: t.fill.replace("{vessel}", &liquid.amphora_name()),
                        price: t.fill_price.clone(),
                        note: liquid.requirement().to_owned(),
                        live: self.supply(liquid, &carried).is_some(),
                        act: Action::Liquid(LiquidAction::Fill(id, liquid)),
                    });
                }
            }
            rows.push(RiteRow {
                label: t.throw.replace("{vessel}", &name),
                price: t.break_price.clone(),
                note: Self::aim_note(),
                live: true,
                act: Action::Liquid(LiquidAction::Throw(id, self.player().pos)),
            });
        }
        rows
    }

    pub(crate) fn resolve_liquid(&mut self, action: LiquidAction, events: &mut Vec<Event>) -> u32 {
        let id = match action {
            LiquidAction::Decant(from, to) => return self.decant(from, to, events),
            LiquidAction::Wash(i) => return self.wash_skin(i, events),
            LiquidAction::Pour(i)
                if self
                    .items
                    .get(i.0 as usize)
                    .is_some_and(|it| it.blood().is_some()) =>
            {
                return self.pour_blood_out(i, events)
            }
            LiquidAction::Fill(i, _) | LiquidAction::Pour(i) | LiquidAction::Throw(i, _) => i,
        };
        let carried = self.carried_items();
        let t = words();
        if !carried.contains(&id) || self.item(id).kind != ItemKind::Amphora {
            events.push(Event::Message(t.missing.clone()));
            return cost::FREE;
        }
        let here = self.player().pos;
        match action {
            LiquidAction::Fill(_, liquid) => {
                if self.amphora_contents(id).is_some() || self.item(id).eternal() {
                    events.push(Event::Message(t.already_full.clone()));
                    return cost::FREE;
                }
                let Some(source) = self.supply(liquid, &carried) else {
                    events.push(Event::Message(liquid.requirement().to_owned()));
                    return cost::FREE;
                };
                match source {
                    Supply::StandingWater => {}
                    Supply::Skin(i) => self.items[i.0 as usize].fuel -= 1,
                    Supply::Flask(i) => self.use_up(i),
                    Supply::Pool(p) => self.consume_blood(p),
                }
                self.items[id.0 as usize].set_liquid_tag(liquid as u32);
                events.push(Event::Message(
                    t.filled.replace("{vessel}", &liquid.amphora_name()),
                ));
            }
            LiquidAction::Pour(_) => {
                let Some(liquid) = self.amphora_contents(id) else {
                    events.push(Event::Message(t.empty.clone()));
                    return cost::FREE;
                };
                self.items[id.0 as usize].set_liquid_tag(0);
                events.push(Event::Message(
                    t.poured.replace("{vessel}", &liquid.amphora_name()),
                ));
                self.splash(here, liquid, events);
            }
            LiquidAction::Throw(_, at) => {
                if !self.can_throw_amphora(at) {
                    events.push(Event::Message(Self::aim_note()));
                    return cost::FREE;
                }
                self.shatter_amphora(id, at, events);
            }
            LiquidAction::Decant(..) | LiquidAction::Wash(_) => unreachable!("answered above"),
        }
        cost::STEP
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{actor::ActorKind, background::Background, schedule::TURN};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn room() -> World {
        let mut world = World::from_rows(
            &[
                "##########",
                "#........#",
                "#.@......#",
                "#........#",
                "##########",
            ],
            Background::Thief,
            42,
        );
        let bag = world.player_bag().unwrap();
        for (i, _, _) in world.container(bag).items() {
            world.destroy_item(i);
        }
        world
    }

    fn carry(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().unwrap();
        w.spawn_item(kind, ItemLocation::Container(bag)).unwrap()
    }

    #[test]
    fn aimed_throw_checks_item_line_and_distance_before_committing() {
        let mut w = room();
        let pot = carry(&mut w, ItemKind::Amphora);
        let oil = carry(&mut w, ItemKind::OilFlask);
        let fill = LiquidAction::Fill(pot, Liquid::Oil);
        assert!(w
            .liquid_rows()
            .iter()
            .any(|r| r.act == Action::Liquid(fill) && r.live));
        w.perform(Action::Liquid(fill));
        assert_eq!(w.item(oil).location, ItemLocation::Gone);
        assert_eq!(w.amphora_contents(pot), Some(Liquid::Oil));
        assert_eq!(w.item(pot).display_name(), Liquid::Oil.amphora_name());
        let bytes = postcard::to_allocvec(&w).unwrap();
        let mut w: World = postcard::from_bytes(&bytes).unwrap();
        w.refresh_sight();
        let throw = w
            .liquid_rows()
            .into_iter()
            .find_map(|r| match r.act {
                Action::Liquid(a) if a.needs_aim() => Some(a),
                _ => None,
            })
            .unwrap();
        let before = w.turn();
        for p in [at(8, 2), at(2, 0), GridPos::new(0, 3, 2)] {
            w.perform(Action::Liquid(throw.aimed(p)));
            assert_eq!(w.turn(), before);
            assert_eq!(w.amphora_contents(pot), Some(Liquid::Oil));
        }
        let act = Action::Liquid(throw.aimed(at(3, 2)));
        w.perform(act);
        assert_eq!(w.spills().len(), 9);
        assert_eq!(w.item(pot).location, ItemLocation::Gone);
        assert!(w.spills().iter().all(|s| s.liquid == Liquid::Oil));
        let turn = w.turn();
        w.perform(act);
        assert_eq!(w.turn(), turn);
    }

    #[test]
    fn skin_pours_water_once_and_the_empty_throw_leaves_no_spill() {
        let mut w = room();
        let pot = carry(&mut w, ItemKind::Amphora);
        let skin = carry(&mut w, ItemKind::Waterskin);
        let drinks = w.item(skin).fuel;
        let fill = Action::Liquid(LiquidAction::Fill(pot, Liquid::Water));
        w.perform(fill);
        w.perform(fill);
        assert_eq!(w.item(skin).fuel, drinks - 1);
        w.perform(Action::Liquid(LiquidAction::Pour(pot)));
        assert!(w.wet(at(2, 2)));
        assert_eq!(w.amphora_contents(pot), None);
        w.time += rules().water_turns * TURN;
        w.player_mut().next_time = w.time;
        w.liquid_turn(&[]);
        w.perform(Action::Liquid(LiquidAction::Throw(pot, at(3, 2))));
        assert_eq!(w.item(pot).location, ItemLocation::Gone);
        assert!(w.spills().is_empty());
    }

    #[test]
    fn wet_floor_quenches_a_pot_and_oil_burns_only_on_connected_ground() {
        let mut w = room();
        let e = &mut vec![];
        w.land_firepot(at(3, 2), e);
        w.splash(at(2, 2), Liquid::Water, e);
        assert!(!w.burning(at(3, 2)));
        assert!(w.burning(at(4, 2)));
        w.ignite_at(at(2, 2), 5, e);
        assert!(!w.burning(at(2, 2)));
        w.splash(at(6, 2), Liquid::Oil, e);
        assert!(w.burning(at(7, 1)));
        assert!(!w.burning(at(8, 1)));
        w.time += recipes().fire_turns * TURN;
        w.brew_turn(1, e);
        assert!(w.small_fires().is_empty() && w.fires().is_empty());

        let mut w = World::from_rows(&["#######", "#@.+..#", "#######"], Background::Thief, 2);
        w.splash(at(2, 1), Liquid::Oil, e);
        w.splash(at(4, 1), Liquid::Oil, e);
        w.ignite_at(at(1, 1), 5, e);
        assert!(w.burning(at(2, 1)));
        assert!(!w.burning(at(3, 1)) && !w.burning(at(4, 1)));
        assert_eq!(w.liquid_at(at(4, 1)), Some(Liquid::Oil));
    }

    #[test]
    fn blood_has_a_witness_ages_and_can_be_washed_away() {
        let mut w = room();
        let p = at(2, 2);
        let bone = w.spawn_actor(ActorKind::BoneWalker, at(6, 2)).unwrap();
        let e = &mut vec![];
        w.spill_actor_wound(bone, true, e);
        assert!(w.spills().is_empty());
        w.liquid_turn(&[Event::ActorMoved {
            actor: ActorId::PLAYER,
            from: at(1, 2),
            to: p,
        }]);
        w.spill_actor_wound(ActorId::PLAYER, true, e);
        assert!((2..=4).contains(&w.spills().len()));
        assert!(w.blood_memory(p).unwrap().contains("Tester"));
        assert!(w.blood_memory(p).unwrap().contains("east"));
        for (turn, bonus) in [
            (0, Some(4)),
            (30, Some(4)),
            (31, Some(0)),
            (151, Some(-2)),
            (501, Some(-4)),
            (2001, None),
        ] {
            w.time = turn * TURN;
            w.liquid_turn(&[]);
            assert_eq!(w.blood_bonus(p), bonus);
        }
        assert!(w.blood_memory(p).unwrap().contains("ancient"));
        w.splash(p, Liquid::Water, e);
        assert!(w.blood_memory(p).is_none());
    }

    #[test]
    fn blasts_exhaust_new_wounds_and_spent_blood_cannot_refill_itself() {
        let mut w = room();
        let pot = carry(&mut w, ItemKind::Amphora);
        let p = at(2, 2);
        w.exhaust_blood(p, 1);
        w.spill_wound(p, true, &[]);
        assert!(w.blood_bonus(p).is_none());
        let fill = Action::Liquid(LiquidAction::Fill(pot, Liquid::Blood));
        w.perform(fill);
        assert_eq!(w.amphora_contents(pot), None);
        w.time += rules().exhausted * TURN;
        w.player_mut().next_time = w.time;
        w.perform(fill);
        assert_eq!(w.amphora_contents(pot), Some(Liquid::Blood));
        assert!(w.blood_memory(p).is_none());
        w.perform(Action::Liquid(LiquidAction::Pour(pot)));
        assert_eq!(w.blood_bonus(p), Some(2));
        w.perform(fill);
        assert_eq!(w.amphora_contents(pot), None);
    }

    #[test]
    fn ranged_breakage_releases_both_an_urn_and_a_fallen_amphora() {
        let mut w = room();
        let pos = at(6, 2);
        let urn = w.spawn_structure(StructureKind::Urn, pos);
        let pot = w
            .spawn_item(ItemKind::Amphora, ItemLocation::Ground(pos))
            .unwrap();
        w.items[pot.0 as usize].fuel = Liquid::Oil as u32;
        w.shatter_at(pos, &mut vec![]);
        assert!(w.structure(urn).gone);
        assert_eq!(w.item(pot).location, ItemLocation::Gone);
        assert_eq!(w.liquid_at(pos), Some(Liquid::Oil));
    }

    #[test]
    fn the_practice_scroll_ignites_the_aimed_throw() {
        use crate::spells::{Aim, Spell};
        let mage = Background::Mage;
        let mut w = World::new_practice(7, mage.name(), mage.character(), Some(mage));
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        let here = GridPos::new(0, 36, 16);
        w.player_mut().pos = here;
        w.qa_school_supplies().unwrap();
        w.refresh_sight();
        let find = |kind| {
            w.carried_items()
                .into_iter()
                .find(|i| w.item(*i).kind == kind)
                .unwrap()
        };
        let pot = find(ItemKind::Amphora);
        let scroll = find(ItemKind::SpellScroll);
        w.perform(Action::Liquid(LiquidAction::Fill(pot, Liquid::Oil)));
        w.perform(Action::Liquid(LiquidAction::Throw(pot, here.offset(3, 0))));
        assert_eq!(w.spills().len(), 9);
        let events = w.perform(Action::Spell(
            Spell::FireHands,
            Aim::new(here.offset(1, 0)),
            Some(scroll),
        ));
        assert_eq!(w.small_fires().len(), 9, "{events:?}");
        assert_eq!(w.item(scroll).location, ItemLocation::Gone);
    }
}
