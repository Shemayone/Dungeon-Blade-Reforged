//! The four prepared arcane workings. A flame travels as part of its vessel.
//! Inscriptions, braziers and untriggered circles stay with the field.
use crate::{
    action::cost,
    ai::State,
    entity::Item,
    liquids::Liquid,
    rite::Ward,
    ritual::{Outcome, Ritual},
    rules::{Skill, MAX_RATING, MIN_RATING},
    ActorId, ActorKind, Dir8, Event, GridPos, ItemId, ItemKind, ItemLocation, OpenState,
    StructureId, StructureKind, Stuck, World,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArcaneRites {
    braziers: Vec<(StructureId, i32)>,
    reversed: Vec<(GridPos, u64)>,
    circles: Vec<(GridPos, u64)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    flame: (i32, i32),
    enchantment: u32,
    ward: (u64, u64),
    ward_bonus: u32,
    break_chance: u32,
    reversed_turns: u64,
    lure: u32,
    sever_radius: u32,
    sever_turns: u64,
    unseal_radius: u32,
    wake: u32,
    falling_stone: i32,
}
static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/arcane_rites.ron")).expect("arcane_rites.ron")
});
fn word(key: &str) -> &'static str {
    static TEXT: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/arcane_rites.ron"
        )))
        .expect("text/arcane_rites.ron")
    });
    &TEXT[key]
}
fn tell(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(word(key).to_owned()));
}
fn near(p: GridPos, q: GridPos, reach: u32) -> bool {
    p.level == q.level && p.distance(q) <= reach
}

// Both fuel values lie beyond any lamp refill or liquid ID. They survive
// packing, shelving, sale and inheritance without adding fields to every item.
const FLAME: u32 = u32::MAX - 1;
const BRILLIANT: u32 = u32::MAX;
impl Item {
    /// Lights it for good.
    pub(crate) fn make_eternal(&mut self) {
        self.fuel = FLAME;
        self.lit = true;
    }

    pub fn eternal(&self) -> bool {
        matches!(self.kind, ItemKind::OilLamp | ItemKind::Amphora) && self.fuel >= FLAME
    }
    pub(crate) fn eternal_radius(&self) -> Option<i32> {
        self.eternal().then(|| {
            if self.fuel == BRILLIANT {
                RULES.flame.1
            } else {
                RULES.flame.0
            }
        })
    }
    pub(crate) fn eternal_name(&self) -> String {
        word("enchanted").replace("{vessel}", self.kind.name())
    }
    pub(crate) fn eternal_value(&self) -> u32 {
        if self.eternal() {
            RULES.enchantment * 10
        } else {
            0
        }
    }
}
enum Vessel {
    Hand(ItemId),
    Brazier(StructureId),
}
impl World {
    /// A vessel on the ground lets a looter choose which item to enchant.
    /// Then favour a brazier, an equipped lamp and finally a packed vessel.
    fn flame_vessel(&self) -> Option<Vessel> {
        let here = self.player().pos;
        let suitable = |&id: &ItemId| {
            let it = self.item(id);
            !it.eternal()
                && (it.kind == ItemKind::OilLamp
                    || it.kind == ItemKind::Amphora && it.liquid_tag() == 0)
        };
        let cell = self.levels[here.level].cell(here.x, here.y)?;
        if let Some(id) = cell.items.iter().copied().find(suitable) {
            return Some(Vessel::Hand(id));
        }
        if let Some((id, _)) = self.structures().find(|(id, s)| {
            !s.gone
                && !s.hidden
                && s.kind == StructureKind::Brazier
                && near(here, s.pos, 1)
                && self.eternal_brazier(*id).is_none()
        }) {
            return Some(Vessel::Brazier(id));
        }
        self.carried_items()
            .into_iter()
            .filter(suitable)
            .min_by_key(|&id| {
                (
                    !matches!(self.item(id).location, ItemLocation::Equipped(_)),
                    self.item(id).kind == ItemKind::Amphora,
                    id,
                )
            })
            .map(Vessel::Hand)
    }
    pub(crate) fn eternal_brazier(&self, id: StructureId) -> Option<i32> {
        self.rituals
            .arcane
            .braziers
            .iter()
            .find(|(b, _)| *b == id)
            .map(|(_, r)| *r)
    }
    fn eternal_flame(&mut self, critical: bool, fumble: bool, events: &mut Vec<Event>) {
        let Some(vessel) = self.flame_vessel() else {
            return;
        };
        let (p, name) = match vessel {
            Vessel::Hand(id) => {
                let k = self.item(id).kind;
                let here = self.player().pos;
                if fumble {
                    self.destroy_item(id);
                } else {
                    let it = &mut self.items[id.0 as usize];
                    it.fuel = if critical { BRILLIANT } else { FLAME };
                    it.lit = false;
                    it.bright = false;
                }
                (here, k.name())
            }
            Vessel::Brazier(id) => {
                let at = self.structure(id).pos;
                if fumble {
                    self.remove_structure(id);
                } else {
                    self.structures[id.0 as usize].state = OpenState::Open;
                    self.rituals.arcane.braziers.push((
                        id,
                        if critical {
                            RULES.flame.1
                        } else {
                            RULES.flame.0
                        },
                    ));
                }
                (at, StructureKind::Brazier.name())
            }
        };
        if fumble {
            tell(events, "burst");
            self.splash(p, Liquid::Oil, events);
            // A solid brazier or an island of water may split the splash.
            for tile in self.splash_cells(p) {
                if self.liquid_at(tile) == Some(Liquid::Oil) {
                    self.ignite_at(tile, crate::brew::recipes().fire_turns, events);
                }
            }
        } else {
            events.push(Event::Message(word("flame").replace("{vessel}", name)));
            self.refresh_sight();
        }
    }

    /// The deliberate touch of a flame uses the same ignition rules as Fire
    /// Hands, with no damage roll. Prefer spilled oil, then loose kindling.
    fn kindling(&self) -> Option<GridPos> {
        let here = self.player().pos;
        if !self.has_eternal_flame()
            && !self.rituals.arcane.braziers.iter().any(|&(id, _)| {
                let b = self.structure(id);
                !b.gone && near(here, b.pos, 1)
            })
            && !self
                .light_sources()
                .iter()
                .any(|&(id, p)| self.item(id).eternal() && near(here, p, 1))
        {
            return None;
        }
        self.splash_cells(here)
            .into_iter()
            .filter(|&p| {
                !self.wet(p)
                    && (self.liquid_at(p) == Some(Liquid::Oil)
                        || self.molds.contains(&p)
                        || self.levels[p.level].cell(p.x, p.y).is_some_and(|c| {
                            c.items.iter().any(|&id| {
                                let it = self.item(id);
                                !it.eternal()
                                    && !it.lit
                                    && ((it.kind == ItemKind::Torch
                                        || crate::oddments::is_lamp(it.kind))
                                        && it.fuel > 0
                                        || matches!(
                                            it.kind,
                                            ItemKind::OilFlask
                                                | ItemKind::Plank
                                                | ItemKind::Rope
                                                | ItemKind::BurialCloth
                                        ))
                            })
                        }))
            })
            .min_by_key(|&p| (self.liquid_at(p) != Some(Liquid::Oil), p == here))
    }
    pub fn can_kindle(&self) -> bool {
        self.kindling().is_some()
    }
    pub(crate) fn kindle(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(at) = self.kindling() else {
            return cost::FREE;
        };
        tell(events, "kindle");
        // Touching a torch or lamp lights its wick. It should not set
        // every piece of equipment on that square alight.
        if self.liquid_at(at) != Some(Liquid::Oil) {
            if let Some(item) = self.levels[at.level].cell(at.x, at.y).and_then(|cell| {
                cell.items.iter().copied().find(|&id| {
                    let it = self.item(id);
                    (it.kind == ItemKind::Torch || crate::oddments::is_lamp(it.kind))
                        && it.fuel > 0
                        && !it.eternal()
                        && !it.lit
                })
            }) {
                self.items[item.0 as usize].lit = true;
                self.refresh_sight();
                return cost::STEP;
            }
        }
        self.kindle_by_player(at, &mut Vec::new(), events);
        cost::STEP
    }

    pub fn forbidden_threshold(&self, at: GridPos) -> bool {
        self.rituals
            .arcane
            .reversed
            .iter()
            .any(|&(p, t)| p == at && t > self.turn())
    }
    fn silver_threshold(&self) -> Option<GridPos> {
        let here = self.player().pos;
        let stair = |p: GridPos| self.levels[p.level].tile(p.x, p.y).level_change().is_some();
        let door = |p: GridPos| {
            self.levels[p.level].cell(p.x, p.y).is_some_and(|c| {
                c.structures.iter().any(|&s| {
                    let st = self.structure(s);
                    !st.gone && matches!(st.kind, StructureKind::Door | StructureKind::Portcullis)
                })
            })
        };
        std::iter::once(here)
            .chain(
                Dir8::ALL
                    .into_iter()
                    .map(|d| here.offset(d.delta().0, d.delta().1)),
            )
            .filter(|&p| stair(p) || self.is_doorway(p))
            .filter(|&p| !self.forbidden_threshold(p) && self.wards().iter().all(|w| w.pos != p))
            .min_by_key(|&p| (!stair(p), !door(p), here.distance(p)))
    }
    fn call_to_seal(&mut self, at: GridPos, reach: u32, only_sleeping: bool) {
        for a in self.actors.iter_mut().skip(1) {
            if a.alive
                && Self::is_the_dead(a.kind)
                && near(a.pos, at, reach)
                && (!only_sleeping || a.mind.state == State::Dormant)
                && !matches!(a.mind.state, State::Hunting | State::Guarding)
            {
                a.parked = false;
                a.revealed = true;
                a.mind.state = State::Investigating;
                a.mind.last_known = Some(at);
                a.mind.arrived_at = None;
            }
        }
    }
    fn inscribe_threshold(&mut self, critical: bool, fumble: bool, events: &mut Vec<Event>) {
        let Some(pos) = self.silver_threshold() else {
            return;
        };
        if fumble {
            let until = self.turn() + RULES.reversed_turns;
            self.rituals.arcane.reversed.push((pos, until));
            self.call_to_seal(pos, RULES.lure, false);
            events.push(Event::Message(
                word("turned").replace("{turns}", &RULES.reversed_turns.to_string()),
            ));
            return;
        }
        let tier = self.player().character.skill(Skill::Witchcraft) as u32
            + if critical { RULES.ward_bonus } else { 0 };
        let turns = if critical { RULES.ward.1 } else { RULES.ward.0 };
        self.sorcery.wards.push(Ward {
            pos,
            until: self.turn() + turns,
            tier,
            told: false,
        });
        events.push(Event::Message(
            word("ward")
                .replace("{tier}", &tier.to_string())
                .replace("{turns}", &turns.to_string()),
        ));
    }
    /// A stronger creature has to break the line to pass. Use the same
    /// contest at the near and far ends of a stair, and for drifting spirits.
    pub(crate) fn stopped_by_ward(
        &mut self,
        id: ActorId,
        to: GridPos,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.sorcery.wards.is_empty() || !Self::is_the_dead(self.actor(id).kind) {
            return false;
        }
        let Some(index) = self
            .wards()
            .iter()
            .position(|w| w.pos == to && w.until > self.turn())
        else {
            return false;
        };
        if !self.warded(id, to) && self.play_rng.percent(RULES.break_chance) {
            self.sorcery.wards.remove(index);
            if self.is_visible(to) {
                tell(events, "break");
            }
            return false;
        }
        self.ward_holds(id, to, events);
        true
    }

    pub fn severing_circles(&self) -> impl Iterator<Item = GridPos> + '_ {
        self.rituals
            .arcane
            .circles
            .iter()
            .filter(|(_, end)| *end > self.turn())
            .map(|&(p, _)| p)
    }

    fn thrall_in_circle(&self, at: GridPos) -> Option<ActorId> {
        self.actors()
            .filter(|(_, a)| {
                a.alive
                    && a.kind == ActorKind::BloodBound
                    && !a.freed
                    && near(a.pos, at, RULES.sever_radius)
            })
            .min_by_key(|(id, a)| (a.pos.distance(at), id.0))
            .map(|(id, _)| id)
    }
    fn unthread(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let actor = self.actor_mut(id);
        actor.freed = true;
        actor.grabbing = false;
        actor.mind.rest = State::Idle;
        actor.mind.state = State::Idle;
        actor.mind.last_known = None;
        actor.mind.arrived_at = None;
        tell(events, "sever");
    }
    fn sever_bond(&mut self, critical: bool, fumble: bool, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if fumble {
            let skills: Vec<_> = Skill::ALL
                .into_iter()
                .filter(|&s| self.player().character.skill(s) > MIN_RATING)
                .collect();
            if skills.is_empty() {
                self.whisperer_comes(None, events);
                tell(events, "haunt");
            } else {
                let skill = self.play_rng.choose(&skills);
                let current = self.player().character.skill(skill);
                self.player_mut()
                    .character
                    .set_skill(skill, current - 1, i32::MAX);
                self.lore.cursed.push(skill);
                events.push(Event::Message(
                    word("curse").replace("{skill}", skill.name()),
                ));
            }
        } else if !self.lore.cursed.is_empty() {
            loop {
                let skill = self.lore.cursed.remove(0);
                let restored = (self.player().character.skill(skill) + 1).min(MAX_RATING);
                self.player_mut()
                    .character
                    .set_skill(skill, restored, i32::MAX);
                events.push(Event::Message(
                    word("purge")
                        .replace("{skill}", skill.name())
                        .replace("{rating}", &restored.to_string()),
                ));
                if !critical || self.lore.cursed.is_empty() {
                    break;
                }
            }
        } else if let Some(id) = self.thrall_in_circle(here) {
            self.unthread(id, events);
        } else if let Some((id, _)) = self.whisperer().and_then(|h| h.piece).filter(|&(id, _)| {
            self.item_pos(id)
                .is_some_and(|p| near(here, p, RULES.sever_radius))
        }) {
            // The piece remains intact. Remove its claim as well as the
            // haunting or the same ghost returns on the very next step.
            events.push(Event::Message(
                word("release_piece").replace("{item}", &self.item(id).display_name()),
            ));
            self.lay_whisperer(events);
        } else if self.sorcery.bound_dead.is_some_and(|(id, _)| {
            self.actor(id).alive && near(self.actor(id).pos, here, RULES.sever_radius)
        }) {
            self.sorcery.bound_dead = None;
            tell(events, "release");
        } else {
            let end = self.turn() + RULES.sever_turns;
            self.rituals.arcane.circles.push((here, end));
            events.push(Event::Message(
                word("circle").replace("{turns}", &RULES.sever_turns.to_string()),
            ));
        }
    }

    /// The field mouth is a single target, reachable from the mound's
    /// edge. Below ground, a room includes its walls. In an uncharted
    /// passage use the circle itself, never a global scan of nearby vaults.
    fn seals_in_reach(&self) -> Vec<StructureId> {
        use StructureKind::*;
        let here = self.player().pos;
        if self.at_camp() {
            return Vec::new();
        }
        if self.is_open_sky(here.level) {
            return self
                .structures()
                .filter(|(id, s)| {
                    !s.gone
                        && s.state == OpenState::Closed
                        && matches!(s.kind, Capstone | BuriedEntrance | Rubble)
                        && self.levels[s.pos.level]
                            .tile(s.pos.x, s.pos.y)
                            .level_change()
                            .is_some()
                        && (near(s.pos, here, RULES.unseal_radius)
                            || (s.kind == BuriedEntrance && self.beside_buried_mound(*id)))
                })
                .min_by_key(|(id, s)| (s.pos.distance(here), id.0))
                .map(|(id, _)| id)
                .into_iter()
                .collect();
        }
        let room = self.rooms.iter().find(|r| r.holds(here));
        self.structures()
            .filter(|(_, s)| {
                if s.gone
                    || !room.map_or_else(
                        || near(s.pos, here, RULES.unseal_radius),
                        |r| r.holds(s.pos),
                    )
                {
                    return false;
                }
                // Explicit allow-list keeps story seals, chains, pillars, lord
                // slabs and the final stair under their own rules.
                match s.kind {
                    Chest => s.hidden || s.locked || s.spiked || s.stuck != Stuck::No,
                    Door | SecretDoor | Sarcophagus | Coffin | BrickedWall | Portcullis
                    | VaultSeal | VaultGate => s.hidden || s.locked || s.state == OpenState::Closed,
                    _ => false,
                }
            })
            .map(|(id, _)| id)
            .collect()
    }
    fn unseal_chamber(&mut self, critical: bool, fumble: bool, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let targets = self.seals_in_reach();
        if fumble {
            for id in targets {
                let st = &mut self.structures[id.0 as usize];
                if matches!(
                    st.kind,
                    StructureKind::Door | StructureKind::Chest | StructureKind::SecretDoor
                ) && !st.broken
                {
                    st.stuck = Stuck::Known;
                    st.state = OpenState::Closed;
                }
            }
            tell(events, "collapse");
            self.call_to_seal(here, RULES.wake, true);
            self.trap_harm(
                crate::trap::TrapKind::Block,
                RULES.falling_stone,
                crate::Location::Head,
                true,
                events,
            );
            return;
        }
        if critical {
            let room = self.rooms.iter().find(|r| r.holds(here));
            let traps: Vec<_> = self
                .traps
                .iter()
                .enumerate()
                .filter(|(_, t)| {
                    !t.found
                        && t.is_armed()
                        && room.map_or_else(
                            || near(t.pos, here, RULES.unseal_radius),
                            |r| r.holds(t.pos),
                        )
                })
                .map(|(id, _)| id)
                .collect();
            for id in traps {
                self.reveal_trap(id, events);
            }
        }
        events.push(Event::Message(
            word("open").replace("{count}", &targets.len().to_string()),
        ));
        let mut noticed = Vec::new();
        for id in targets {
            if self.structure(id).kind.is_burial() {
                self.spell_lifts_lid(id, &mut noticed, events);
            }
            self.uncover_structure(id);
            let st = &mut self.structures[id.0 as usize];
            let (at, kind) = (st.pos, st.kind);
            st.locked = false;
            st.spiked = false;
            st.stuck = Stuck::No;
            // Locks turn silently. A chest keeps its lid shut and its
            // mechanism live. Grave lids lift, leaving any trap armed.
            if kind == StructureKind::Chest {
                continue;
            }
            st.state = OpenState::Open;
            if matches!(
                kind,
                StructureKind::Coffin | StructureKind::Sarcophagus | StructureKind::PitGrave
            ) {
                self.story.opened += 1;
                self.unseal(id, events, true);
                self.disturb(at, events);
            }
            if kind == StructureKind::BuriedEntrance {
                self.mark_dug_entrance(at, events);
            }
            self.vault_forced(id);
        }
        self.refresh_sight();
    }

    pub(crate) fn arcane_site(&self, rite: Ritual) -> Result<(), String> {
        match rite {
            Ritual::EternalFlame if self.flame_vessel().is_none() => Err(word("vessel").to_owned()),
            Ritual::WardTheThreshold if self.silver_threshold().is_none() => {
                Err(word("threshold").to_owned())
            }
            Ritual::SeverTheThread if self.severing_circles().any(|at| at == self.player().pos) => {
                Err(word("spent").to_owned())
            }
            Ritual::Unseal if self.seals_in_reach().is_empty() => Err(word("sealed").to_owned()),
            _ => Ok(()),
        }
    }
    pub(crate) fn arcane_complete(
        &mut self,
        rite: Ritual,
        outcome: Outcome,
        events: &mut Vec<Event>,
    ) {
        let critical = matches!(outcome, Outcome::Critical);
        let fumble = matches!(outcome, Outcome::Fumble);
        match rite {
            Ritual::EternalFlame => self.eternal_flame(critical, fumble, events),
            Ritual::WardTheThreshold => self.inscribe_threshold(critical, fumble, events),
            Ritual::SeverTheThread => {
                if !fumble {
                    self.sever_vergevil(events);
                }
                self.sever_bond(critical, fumble, events)
            }
            Ritual::Unseal => self.unseal_chamber(critical, fumble, events),
            _ => unreachable!("expected an arcane rite"),
        }
    }
    pub(crate) fn arcane_rites_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        self.rituals.arcane.reversed.retain(|&(_, end)| end > now);
        if self.rituals.arcane.circles.is_empty() {
            return;
        }
        let active = std::mem::take(&mut self.rituals.arcane.circles);
        for (center, end) in active {
            if end <= now {
                continue;
            }
            if self.wet(center)
                || Dir8::ALL.into_iter().any(|d| {
                    let (x, y) = d.delta();
                    self.wet(center.offset(x, y))
                })
            {
                if self.is_visible(center) {
                    tell(events, "washed");
                }
            } else if let Some(id) = self.thrall_in_circle(center) {
                self.unthread(id, events);
            } else {
                self.rituals.arcane.circles.push((center, end));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        background::Background, schedule::TURN, tile::MOUND_ENTRANCE, Action, Tile, TrapKind,
    };
    use Ritual::*;
    fn chamber() -> World {
        World::from_rows(
            &[
                "############",
                "#..........#",
                "#..........#",
                "#...@......#",
                "#..........#",
                "#..........#",
                "############",
            ],
            Background::Mage,
            8,
        )
    }
    fn do_rite(w: &mut World, r: Ritual, outcome: Outcome) {
        w.arcane_site(r).unwrap();
        w.arcane_complete(r, outcome, &mut vec![]);
    }

    #[test]
    fn a_lamp_keeps_its_flame_in_a_pack_on_the_floor_and_after_a_reload() {
        let mut w = chamber();
        let here = w.player().pos;
        let id = w
            .spawn_item(ItemKind::OilLamp, ItemLocation::Ground(here))
            .unwrap();
        let price = w.item(id).value();
        do_rite(&mut w, EternalFlame, Outcome::Success);
        assert!(w.item(id).value() > price);
        assert!(w.item(id).display_name().contains("eternal"));
        assert_eq!(w.flame_radius(id), Some(6));
        assert!(w.light_sources().contains(&(id, here)));
        let bag = w.player_bag().unwrap();
        assert!(w.move_to_container(id, bag, None));
        assert!(!w.light_sources().iter().any(|&(i, _)| i == id));
        w.drop_item(id);
        w.splash(here, Liquid::Water, &mut vec![]);
        w.snuff_near(here, &mut vec![]);
        w.burn(0, 100_000 * TURN);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        w.refresh_sight();
        assert!(w.light_sources().contains(&(id, here)));
        assert!(w.sight().brightness(here.offset(3, 0)) > 0);
        assert!(w.light_interaction(id).is_none());
    }
    #[test]
    fn an_enchanted_amphora_cannot_be_filled_and_can_light_oil_or_a_torch() {
        let mut w = chamber();
        let here = w.player().pos;
        let jar = w
            .spawn_item(ItemKind::Amphora, ItemLocation::Ground(here))
            .unwrap();
        do_rite(&mut w, EternalFlame, Outcome::Critical);
        assert_eq!(w.flame_radius(jar), Some(8));
        let bag = w.player_bag().unwrap();
        assert!(w.move_to_container(jar, bag, None));
        let spent = w.resolve_liquid(
            crate::liquids::LiquidAction::Fill(jar, Liquid::Water),
            &mut vec![],
        );
        assert_eq!(spent, 0);
        assert!(w.item(jar).eternal());
        w.drop_item(jar);
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Ground(here))
            .unwrap();
        assert_eq!(w.kindle(&mut vec![]), cost::STEP);
        assert!(w.item(torch).lit);
        assert!(!w.burning(here));
        w.splash(here.offset(2, 0), Liquid::Oil, &mut vec![]);
        assert!(w.can_kindle());
        w.kindle(&mut vec![]);
        assert!(w.burning(here.offset(3, 0)));
        w.shatter_amphora(jar, here, &mut vec![]);
        assert!(!w.light_sources().iter().any(|&(i, _)| i == jar));
    }
    #[test]
    fn a_brazier_holds_the_flame_but_a_fumbled_vessel_bursts() {
        let mut w = chamber();
        let here = w.player().pos;
        let b = w.spawn_structure(StructureKind::Brazier, here.offset(1, 0));
        do_rite(&mut w, EternalFlame, Outcome::Success);
        assert_eq!(w.eternal_brazier(b), Some(6));
        let jar = w
            .spawn_item(ItemKind::Amphora, ItemLocation::Ground(here))
            .unwrap();
        do_rite(&mut w, EternalFlame, Outcome::Fumble);
        assert_eq!(w.item(jar).location, ItemLocation::Gone);
        assert!(w.burning(here));
        assert!(w.burning(here.offset(-1, -1)));
    }
    #[test]
    fn spirits_and_walkers_stop_at_a_threshold_living_rats_cross() {
        let mut w = chamber();
        let here = w.player().pos;
        let at = here.offset(1, 0);
        let door = w.spawn_structure(StructureKind::Door, at);
        w.structures[door.0 as usize].state = OpenState::Open;
        let from = at.offset(1, 0);
        let id = w.spawn_actor(ActorKind::MourningShade, from).unwrap();
        do_rite(&mut w, WardTheThreshold, Outcome::Critical);
        let ward = w.wards()[0];
        assert_eq!(ward.pos, at);
        assert_eq!(ward.until, w.turn() + 25_920);
        assert_eq!(
            ward.tier,
            w.player().character.skill(Skill::Witchcraft) as u32 + 1
        );
        w.drift(id, here, &mut vec![]);
        assert_eq!(w.actor(id).pos, from);
        w.actor_mut(id).kind = ActorKind::BoneWalker;
        w.move_creature(id, at, &mut vec![]);
        assert_eq!(w.actor(id).pos, from);
        w.actor_mut(id).kind = ActorKind::RatPack;
        w.move_creature(id, at, &mut vec![]);
        assert_eq!(w.actor(id).pos, at);
    }
    #[test]
    fn a_reversed_ward_calls_the_dead_and_keeps_the_caster_out_for_a_hundred_turns() {
        let mut w = chamber();
        let here = w.player().pos;
        let at = here.offset(1, 0);
        let door = w.spawn_structure(StructureKind::Door, at);
        w.structures[door.0 as usize].state = OpenState::Open;
        let id = w
            .spawn_actor(ActorKind::BoneWalker, here.offset(4, 0))
            .unwrap();
        w.actor_mut(id).mind.state = State::Dormant;
        do_rite(&mut w, WardTheThreshold, Outcome::Fumble);
        assert_eq!(w.actor(id).mind.last_known, Some(at));
        assert!(w.forbidden_threshold(at));
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, here);
        w.time += 100 * TURN;
        w.arcane_rites_turn(&mut vec![]);
        assert!(!w.forbidden_threshold(at));
    }
    #[test]
    fn a_severing_circle_frees_one_thrall_or_washes_away() {
        let mut w = chamber();
        let here = w.player().pos;
        do_rite(&mut w, SeverTheThread, Outcome::Success);
        assert_eq!(w.severing_circles().next(), Some(here));
        let id = w
            .spawn_actor(ActorKind::BloodBound, here.offset(1, 1))
            .unwrap();
        w.actor_mut(id).grabbing = true;
        w.arcane_rites_turn(&mut vec![]);
        assert!(w.actor(id).freed);
        assert!(!w.actor(id).grabbing);
        assert_eq!(w.severing_circles().count(), 0);
        do_rite(&mut w, SeverTheThread, Outcome::Success);
        w.splash(here, Liquid::Water, &mut vec![]);
        w.arcane_rites_turn(&mut vec![]);
        assert_eq!(w.severing_circles().count(), 0);
    }
    #[test]
    fn a_claim_on_a_stolen_torc_can_be_severed_without_losing_the_torc() {
        let mut w = chamber();
        let at = w.player().pos.offset(2, 0);
        let item = w
            .lay_wanted_piece(crate::Find::plain(ItemKind::Torc), at)
            .unwrap();
        let bag = w.player_bag().unwrap();
        assert!(w.move_to_container(item, bag, None));
        w.haunt_settle(&mut vec![]);
        assert_eq!(w.whisperer().unwrap().piece, Some((item, at)));
        do_rite(&mut w, SeverTheThread, Outcome::Success);
        w.haunt_settle(&mut vec![]);
        assert!(w.whisperer().is_none());
        assert!(w.carried_items().contains(&item));
    }

    #[test]
    fn severing_breaks_a_curse_on_success_and_every_curse_on_a_critical() {
        let mut w = chamber();
        let before = w.player().character.clone();
        for _ in 0..3 {
            do_rite(&mut w, SeverTheThread, Outcome::Fumble);
        }
        assert_eq!(w.lore.cursed.len(), 3);
        do_rite(&mut w, SeverTheThread, Outcome::Success);
        assert_eq!(w.lore.cursed.len(), 2);
        do_rite(&mut w, SeverTheThread, Outcome::Critical);
        assert!(w.lore.cursed.is_empty());
        assert_eq!(w.player().character, before);
    }
    #[test]
    fn unseal_turns_locks_and_raises_lids_but_keeps_the_deep_seal_and_live_traps() {
        let mut w = chamber();
        let here = w.player().pos;
        let chest = w.spawn_structure(StructureKind::Chest, here.offset(0, 1));
        w.structures[chest.0 as usize].locked = true;
        let door = w.spawn_structure(StructureKind::SecretDoor, here.offset(1, 0));
        w.structures[door.0 as usize].hidden = true;
        let lid = w.spawn_structure(StructureKind::Sarcophagus, here.offset(-1, 0));
        let trap = w.attach_trap(TrapKind::Crossbow, lid, 1);
        let story = w.spawn_structure(StructureKind::DeepSeal, here.offset(2, 1));
        let far = w.spawn_structure(StructureKind::Door, here.offset(5, 0));
        do_rite(&mut w, Unseal, Outcome::Critical);
        assert!(!w.structure(chest).locked);
        assert!(
            w.arcane_site(Unseal).is_err(),
            "an unlocked chest is no seal"
        );
        assert!(!w.structure(door).hidden && w.is_passable(w.structure(door).pos));
        assert_eq!(w.structure(lid).state, OpenState::Open);
        assert_eq!(w.structure(story).state, OpenState::Closed);
        assert_eq!(w.structure(far).state, OpenState::Closed);
        assert!(w.traps[trap].is_armed() && w.traps[trap].found);
        w.rummage(lid, &mut vec![]);
        assert!(w.traps[trap].sprung);
    }
    #[test]
    fn unseal_opens_only_the_nearest_surface_mouth_and_marks_the_entrance() {
        let mut w = chamber();
        let here = GridPos::new(0, 8, 7);
        w.player_mut().pos = here;
        let at = here.offset(0, 1);
        let other = here.offset(2, 0);
        for p in [at, other] {
            w.levels[0].set_tile(p.x, p.y, Tile::Mound(MOUND_ENTRANCE));
        }
        let buried = w.spawn_structure(StructureKind::BuriedEntrance, at);
        let slab = w.spawn_structure(StructureKind::Capstone, other);
        do_rite(&mut w, Unseal, Outcome::Success);
        assert_eq!(w.structure(buried).state, OpenState::Open);
        assert_eq!(w.structure(slab).state, OpenState::Closed);
        assert!(w.is_remembered(at));
    }
}
