//! Climbing and looking gear: the grapnel thrown up a shaft, climbing a
//! shaft bare-handed, the hand mirror under a door, the caged finch that
//! falls quiet before bad air, and splicing a rope a beetle has parted.
//! The block and tackle lives with the long jobs (`task.rs`) and the
//! climb, and the smith's spikes with the camp.

use crate::action::cost;
use crate::actor::ActorId;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::trap::TrapKind;
use crate::world::{Event, World};
use crate::wound::Location;

/// Turns to throw the grapnel once.
pub const GRAPNEL: u32 = 200;
/// How loud iron hooks are, landing on stone.
pub const GRAPNEL_LOUD: i32 = 4;
/// Climbing bare-handed takes twice the time a rope does.
pub const FREE_CLIMB: u32 = 2000;
/// Stamina a bare-handed climb costs.
pub const FREE_CLIMB_STAMINA: i32 = 2;
/// Damage of a fall from part way up, and of a fall all the way down.
pub const FALL_BACK: i32 = 3;
pub const FALL_DOWN: i32 = 5;
/// Turns to splice a parted rope.
pub const SPLICE: u32 = 1000;
/// Turns to look under a door with the mirror.
pub const MIRROR: u32 = 200;
/// How far beyond a door the mirror shows, by the looter's own light.
pub const MIRROR_REACH: u32 = 4;
/// How near bad air or mold must be before the finch falls quiet.
pub const FINCH_REACH: i32 = 2;

impl World {
    /// Whether the looter has one of these about them.
    pub fn carries(&self, kind: ItemKind) -> bool {
        self.carried_count(kind) > 0
    }

    fn check_with_wounds(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> bool {
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        if skill == Skill::Dodge {
            modifiers.extend(self.burden_modifier());
        }
        let result = check::check(&mut self.play_rng, &character, skill, difficulty, modifiers);
        let ok = result.success;
        events.push(Event::Check(result));
        ok
    }

    // ---- the grapnel -------------------------------------------------------

    /// At the foot of a shaft with no rope down it, with a grapnel and a
    /// rope to throw up.
    pub fn can_throw_grapnel(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        st.kind == StructureKind::ShaftFoot
            && !self.rope_at(id)
            && self.shaft_over(st.pos).is_some()
            && self.carries(ItemKind::Grapnel)
            && self.best_tool(ItemKind::Rope).is_some()
    }

    /// Throws the grapnel up the shaft on the looter's rope: Marksmanship
    /// at Standard. When it bites, the rope hangs from the lip as if tied
    /// there, and the grapnel is shaken loose and kept once the looter is
    /// up. When it does not, it comes back down, loudly.
    pub(crate) fn throw_grapnel(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let at = self.structure(id).pos;
        if !(here == at || here.is_adjacent(at)) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        if !self.can_throw_grapnel(id) {
            events.push(Event::Message(
                "You need a grapnel and a rope, and a shaft with no rope down it.".into(),
            ));
            return cost::FREE;
        }
        let (Some(top), Some((rope, _))) = (self.shaft_over(at), self.best_tool(ItemKind::Rope))
        else {
            return cost::FREE;
        };
        let lip = self.structure(top).pos;
        if self.check_with_wounds(Skill::Marksmanship, Difficulty::Standard, events) {
            self.detach(rope);
            self.items[rope.0 as usize].location = ItemLocation::Gone;
            self.structures[top.0 as usize].rope = Some(rope);
            self.make_noise(
                lip,
                GRAPNEL_LOUD,
                Sound::RopeDrop,
                ActorId::PLAYER,
                true,
                events,
            );
            events.push(Event::Message(
                "The grapnel goes up into the dark, scrapes, and bites. You lean your weight on the rope and it holds."
                    .into(),
            ));
        } else {
            self.make_noise(
                here,
                GRAPNEL_LOUD,
                Sound::RopeDrop,
                ActorId::PLAYER,
                true,
                events,
            );
            events.push(Event::Message(
                "The grapnel clatters on stone somewhere above and comes back down the shaft at you."
                    .into(),
            ));
        }
        GRAPNEL
    }

    // ---- climbing bare-handed ------------------------------------------------

    /// A shaft with no rope down it, from the top or from the foot.
    pub fn can_free_climb(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        match st.kind {
            StructureKind::Shaft => st.rope.is_none(),
            StructureKind::ShaftFoot => self.shaft_over(st.pos).is_some() && !self.rope_at(id),
            _ => false,
        }
    }

    /// Climbs a shaft with nothing but hands and feet: unburdened, two
    /// stamina, Dodge at Hard. A failure going up is a fall back to the
    /// foot (3 damage to the legs, no armour); going down it is a fall the
    /// rest of the way (5).
    pub(crate) fn free_climb(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at) = (st.kind, st.pos);
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        let here = self.player().pos;
        if !(here == at || here.is_adjacent(at)) {
            return fail("You can't reach that.");
        }
        if !self.can_free_climb(id) {
            return fail("There is no climbing that.");
        }
        if self.held_by().is_some() {
            return fail("Not while something has hold of you.");
        }
        if self.is_loaded() {
            return fail("Not with that load. A climb without a rope wants a light back.");
        }
        if self.player().stamina < FREE_CLIMB_STAMINA {
            return fail("You are too spent to trust your fingers to the stone. Rest first.");
        }
        let down = kind == StructureKind::Shaft;
        let Some(arrival) = self.climb_arrival(kind, at) else {
            return fail("Something is in the way at the other end.");
        };
        self.player_mut().stamina -= FREE_CLIMB_STAMINA;
        self.toiling = true;
        let made_it = self.check_with_wounds(Skill::Dodge, Difficulty::Hard, events);
        self.make_noise(here, 2, Sound::RopeClimb, ActorId::PLAYER, true, events);
        if !made_it && !down {
            events.push(Event::Message(
                "Halfway up a hold crumbles under your fingers, and you come down hard.".into(),
            ));
            self.make_noise(here, 4, Sound::BodyFall, ActorId::PLAYER, true, events);
            self.last_harm = "a fall".into();
            self.hurt_player_with(
                FALL_BACK,
                Location::Legs,
                crate::actor::ActorKind::Looter,
                false,
                events,
            );
            return FREE_CLIMB / 2;
        }
        self.player_mut().pos = arrival;
        events.push(Event::LevelChanged { down });
        if made_it {
            events.push(Event::Message(
                if down {
                    "You go down the shaft by cracks and knobs of stone, slowly, and drop the last bit."
                } else {
                    "You go up the shaft by cracks and knobs of stone, and drag yourself over the lip."
                }
                .into(),
            ));
        } else {
            events.push(Event::Message(
                "A hold breaks off in your hand, and the shaft goes by in a rush.".into(),
            ));
            self.make_noise(arrival, 4, Sound::BodyFall, ActorId::PLAYER, true, events);
            self.last_harm = "a fall".into();
            self.hurt_player_with(
                FALL_DOWN,
                Location::Legs,
                crate::actor::ActorKind::Looter,
                false,
                events,
            );
        }
        self.glance_about(events);
        FREE_CLIMB
    }

    // ---- the hand mirror -----------------------------------------------------

    /// A shut door beside the looter (not on a slant) to look under.
    pub fn door_for_mirror(&self) -> Option<StructureId> {
        let here = self.player().pos;
        [Dir8::N, Dir8::S, Dir8::E, Dir8::W]
            .into_iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                here.offset(dx, dy)
            })
            .find_map(|p| {
                self.levels[p.level]
                    .cell(p.x, p.y)?
                    .structures
                    .iter()
                    .copied()
                    .find(|s| {
                        let st = self.structure(*s);
                        st.kind == StructureKind::Door && st.state == OpenState::Closed
                    })
            })
    }

    /// What stands within the mirror's reach on the far side of a door:
    /// cells that can be walked to from the cell beyond it without going
    /// back through it, at most `MIRROR_REACH` steps.
    fn beyond_the_door(&self, door: StructureId) -> Vec<ActorId> {
        let here = self.player().pos;
        let at = self.structure(door).pos;
        let beyond = at.offset(at.x - here.x, at.y - here.y);
        if !self.is_passable(beyond) {
            return Vec::new();
        }
        let mut seen = vec![beyond];
        let mut edge = vec![beyond];
        for _ in 0..MIRROR_REACH {
            let mut next = Vec::new();
            for p in edge {
                for d in Dir8::ALL {
                    let (dx, dy) = d.delta();
                    let q = p.offset(dx, dy);
                    if q == at || q == here || seen.contains(&q) || !self.is_passable(q) {
                        continue;
                    }
                    seen.push(q);
                    next.push(q);
                }
            }
            edge = next;
        }
        let mut out: Vec<ActorId> = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && seen.contains(&a.pos)
                    && self.hire.hands.iter().all(|h| h.actor != Some(*id))
            })
            .map(|(id, _)| id)
            .collect();
        out.sort_by_key(|id| id.0);
        out
    }

    /// Looks under a shut door with the mirror, by the looter's own light:
    /// what is close beyond it is named, and nothing there knows.
    pub(crate) fn look_under(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(door) = self.door_for_mirror() else {
            events.push(Event::Message(
                "There is no shut door beside you to look under.".into(),
            ));
            return cost::FREE;
        };
        if self.carried_light().is_none() {
            events.push(Event::Message(
                "You angle the mirror under the door. It shows dark, and more dark.".into(),
            ));
            return MIRROR;
        }
        let there = self.beyond_the_door(door);
        let mut names: Vec<(String, u32)> = Vec::new();
        for id in &there {
            let name = self.actor(*id).kind.name().to_string();
            match names.iter_mut().find(|(n, _)| *n == name) {
                Some((_, count)) => *count += 1,
                None => names.push((name, 1)),
            }
            self.actors[id.0 as usize].revealed = true;
        }
        let text = if names.is_empty() {
            "You angle the mirror under the door. Floor, the foot of a wall, nothing that moves."
                .to_string()
        } else {
            let list: Vec<String> = names
                .iter()
                .map(|(name, n)| match n {
                    1 => format!("{} {name}", a_or_an(name)),
                    n => format!("{n} {}", plural(name)),
                })
                .collect();
            format!(
                "You angle the mirror under the door. Close beyond it: {}.",
                join_and(&list)
            )
        };
        events.push(Event::Message(text));
        MIRROR
    }

    // ---- the caged finch -----------------------------------------------------

    /// After every action: a carried finch dies in gas or spores, and falls
    /// quiet when gas waits in the floor or mold grows within two tiles.
    pub(crate) fn finch_settle(&mut self, events: &mut Vec<Event>) {
        let Some(finch) = self
            .carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == ItemKind::CagedFinch)
        else {
            return;
        };
        let here = self.player().pos;
        let now = self.turn();
        let in_gas = self
            .clouds()
            .iter()
            .any(|c| c.until > now && c.pos.level == here.level && c.pos.distance(here) <= 1);
        if in_gas {
            self.destroy_item(finch);
            events.push(Event::Message(
                "The finch drops from its perch to the floor of the cage and does not move again."
                    .into(),
            ));
            return;
        }
        let near = |p: GridPos| p.level == here.level && p.distance(here) as i32 <= FINCH_REACH;
        let gas = (0..self.traps().len()).find(|t| {
            let trap = &self.traps()[*t];
            matches!(
                trap.kind,
                TrapKind::ChokingGas | TrapKind::SleepingGas | TrapKind::PanicGas
            ) && trap.is_armed()
                && !trap.found
                && near(trap.pos)
                && !self.finch_hushed.contains(&trap.pos)
        });
        let mold = self
            .molds
            .iter()
            .copied()
            .find(|m| near(*m) && !self.finch_hushed.contains(m));
        let Some(cause) = gas.map(|t| self.traps()[t].pos).or(mold) else {
            return;
        };
        self.finch_hushed.push(cause);
        events.push(Event::Message(
            "The finch has stopped singing. It sits hunched on its perch, and the air tastes of nothing you can name."
                .into(),
        ));
    }

    // ---- a parted rope ---------------------------------------------------------

    /// Splices a rope a beetle gnawed through: Crafting at Standard, ten
    /// turns. A failure wastes the time; the lengths are still there.
    pub(crate) fn splice(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        if self.check_with_wounds(Skill::Crafting, Difficulty::Standard, events) {
            self.items[id.0 as usize].kind = ItemKind::Rope;
            events.push(Event::Message(
                "You unlay the ends, marry the strands and work them back in. It is one rope again, a little shorter and a little thicker in the middle."
                    .into(),
            ));
        } else {
            events.push(Event::Message(
                "The strands will not lie down for you. The splice pulls apart at the first tug."
                    .into(),
            ));
        }
        SPLICE
    }
}

impl World {
    /// For the test scripts: "kit" puts a grapnel, a block and tackle, a
    /// mirror, a finch and a parted rope in the pack; "gas" hides a gas
    /// trap two tiles off; "splice" splices the parted rope until it holds.
    pub fn qa_gear(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        match what {
            "kit" => {
                for kind in [
                    ItemKind::Grapnel,
                    ItemKind::BlockAndTackle,
                    ItemKind::HandMirror,
                    ItemKind::CagedFinch,
                    ItemKind::PartedRope,
                ] {
                    self.hand(crate::loot::Find::plain(kind), &mut events);
                }
            }
            "gas" => {
                let here = self.player().pos;
                let spot = Dir8::ALL.into_iter().find_map(|d| {
                    let (dx, dy) = d.delta();
                    let p = here.offset(dx * 2, dy * 2);
                    let between = here.offset(dx, dy);
                    (self.is_passable(p) && self.is_passable(between)).then_some(p)
                });
                if let Some(p) = spot {
                    self.add_trap(TrapKind::ChokingGas, p, 1);
                }
            }
            "splice" => {
                for _ in 0..30 {
                    let Some(parted) = self
                        .carried_items()
                        .into_iter()
                        .find(|i| self.item(*i).kind == ItemKind::PartedRope)
                    else {
                        break;
                    };
                    events.extend(self.perform(crate::action::Action::UseItem(parted)));
                }
            }
            _ => {}
        }
        events
    }

    /// For the test scripts: the gear carried and how the finch is.
    pub fn gear_line(&self) -> String {
        format!(
            "grapnel {} tackle {} mirror {} finch {} hushed {} parted {} rope {}",
            self.carries(ItemKind::Grapnel),
            self.carries(ItemKind::BlockAndTackle),
            self.carries(ItemKind::HandMirror),
            self.carries(ItemKind::CagedFinch),
            self.finch_hushed.len(),
            self.carried_count(ItemKind::PartedRope),
            self.carried_count(ItemKind::Rope),
        )
    }
}

pub(crate) fn a_or_an(name: &str) -> &'static str {
    match name.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

fn plural(name: &str) -> String {
    if name.ends_with("dead") || name.ends_with('s') {
        name.to_string()
    } else {
        format!("{name}s")
    }
}

fn join_and(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::camp::Deal;
    use crate::entity::EquipSlot;
    use crate::world::{Interaction, InteractionTarget};

    fn at(level: usize, x: i32, y: i32) -> GridPos {
        GridPos::new(level, x, y)
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().expect("a bag");
        w.spawn_item(kind, ItemLocation::Container(bag))
            .expect("room in the bag")
    }

    fn strip(w: &mut World, kinds: &[ItemKind]) {
        for id in w.carried_items() {
            if kinds.contains(&w.item(id).kind) {
                w.destroy_item(id);
            }
        }
    }

    /// A shaft from the surface down to a crypt floor, the looter beside
    /// its foot, alone, with no rope.
    fn shaft() -> (World, StructureId, StructureId) {
        let mut w = World::new_demo(11);
        w.no_wandering = true;
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        let top = w.spawn_structure(StructureKind::Shaft, at(0, 30, 30));
        for y in 29..=31 {
            for x in 29..=31 {
                w.levels[1].set_tile(x, y, crate::tile::Tile::StoneFloor { variant: 0 });
            }
        }
        let foot = w.spawn_structure(StructureKind::ShaftFoot, at(1, 30, 30));
        strip(
            &mut w,
            &[ItemKind::Rope, ItemKind::Grapnel, ItemKind::BlockAndTackle],
        );
        w.player_mut().pos = at(1, 30, 31);
        w.refresh_sight();
        (w, top, foot)
    }

    /// Coin by the stone, to a burden.
    fn load(w: &mut World, burden: crate::carry::Burden) {
        let limit = w.carry_limit();
        let want = match burden {
            crate::carry::Burden::Burdened => limit + limit / 4,
            _ => limit * 2 - 5,
        };
        let short = want - w.carried_weight();
        let coins = give(w, ItemKind::Coins);
        w.items[coins.0 as usize].count = short * 10;
        assert_eq!(w.burden(), burden);
    }

    fn fresh(w: &mut World) {
        w.panic_left = 0;
        let p = w.player_mut();
        p.dread = 0;
        p.health.wounds.clear();
        p.stamina = p.stamina_max();
    }

    #[test]
    fn a_grapnel_throws_the_rope_up_from_the_foot() {
        let (mut w, top, foot) = shaft();
        let target = InteractionTarget::Structure(foot);
        let offered = |w: &World, what| w.interactions_at(at(1, 30, 30)).contains(&(target, what));
        assert!(!offered(&w, Interaction::ThrowGrapnel));
        give(&mut w, ItemKind::Grapnel);
        assert!(!offered(&w, Interaction::ThrowGrapnel), "no rope to throw");
        give(&mut w, ItemKind::Rope);
        assert!(offered(&w, Interaction::ThrowGrapnel));
        let (mut bit, mut missed) = (0, 0);
        for seed in 0..40 {
            w.play_rng = crate::rng::Rng::new(seed);
            let before = w.turn();
            w.perform(Action::Interact(target, Interaction::ThrowGrapnel));
            assert_eq!(w.turn() - before, 2);
            if w.rope_at(foot) {
                bit += 1;
                assert!(
                    w.best_tool(ItemKind::Rope).is_none(),
                    "the rope is up the shaft"
                );
                w.structures[top.0 as usize].rope = None;
                give(&mut w, ItemKind::Rope);
            } else {
                missed += 1;
                assert!(w.best_tool(ItemKind::Rope).is_some());
            }
            assert!(w.carries(ItemKind::Grapnel));
        }
        assert!(bit > 0 && missed > 0, "{bit} bit, {missed} missed");
        // Once it bites, up the rope like any other.
        while !w.rope_at(foot) {
            w.perform(Action::Interact(target, Interaction::ThrowGrapnel));
        }
        assert!(!offered(&w, Interaction::ThrowGrapnel));
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.player().pos.level, 0);
        assert!(w.carries(ItemKind::Grapnel), "shaken loose and kept");
    }

    #[test]
    fn a_shaft_can_be_climbed_bare_handed_light_and_at_a_risk() {
        let (mut w, top, foot) = shaft();
        let target = InteractionTarget::Structure(foot);
        assert!(w
            .interactions_at(at(1, 30, 30))
            .contains(&(target, Interaction::FreeClimb)));
        let (mut up, mut fell) = (0, 0);
        for seed in 0..40 {
            fresh(&mut w);
            w.player_mut().pos = at(1, 30, 31);
            w.play_rng = crate::rng::Rng::new(seed);
            let stamina = w.player().stamina;
            w.perform(Action::Interact(target, Interaction::FreeClimb));
            assert!(w.player().stamina <= stamina - FREE_CLIMB_STAMINA);
            if w.player().pos.level == 0 {
                up += 1;
                assert!(w.player().health.wounds.is_empty());
            } else {
                fell += 1;
                assert_eq!(w.player().pos, at(1, 30, 31), "back where they began");
                let p = w.player();
                assert!(
                    !p.health.wounds.is_empty() || p.stamina < stamina - FREE_CLIMB_STAMINA,
                    "a fall hurts"
                );
            }
        }
        assert!(up > 0 && fell > 0, "{up} up, {fell} fell");
        // Going down, a fall still ends at the foot.
        let down = InteractionTarget::Structure(top);
        for seed in 0..10 {
            fresh(&mut w);
            w.player_mut().pos = at(0, 30, 31);
            w.refresh_sight();
            w.play_rng = crate::rng::Rng::new(seed);
            let events = w.perform(Action::Interact(down, Interaction::FreeClimb));
            assert_eq!(w.player().pos, at(1, 30, 30), "{events:?}");
        }
        // Not with a load, and not where a rope hangs.
        fresh(&mut w);
        w.player_mut().pos = at(1, 30, 31);
        load(&mut w, crate::carry::Burden::Burdened);
        let before = w.turn();
        w.perform(Action::Interact(target, Interaction::FreeClimb));
        assert_eq!((w.turn(), w.player().pos.level), (before, 1));
        let rope = give(&mut w, ItemKind::Rope);
        w.detach(rope);
        w.structures[top.0 as usize].rope = Some(rope);
        assert!(!w.can_free_climb(foot) && !w.can_free_climb(top));
    }

    #[test]
    fn a_block_and_tackle_lifts_quietly_slowly_and_hauls_a_load_up_a_rope() {
        let rows: &[&str] = &["######", "#@S..#", "######"];
        let mut w = World::from_rows(rows, Background::Thief, 2);
        let lid = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sarcophagus)
            .map(|(id, _)| id)
            .unwrap();
        let plain = w.task_base_turns(crate::task::Job::PryLid, lid);
        give(&mut w, ItemKind::BlockAndTackle);
        assert_eq!(w.task_base_turns(crate::task::Job::PryLid, lid), plain * 2);
        w.perform(Action::Interact(
            InteractionTarget::Structure(lid),
            Interaction::Work(crate::task::Job::PryLid),
        ));
        let task = w.task().expect("at work on the lid");
        assert!(
            task.loudness < crate::task::din::CROWBAR,
            "quieter than a crowbar"
        );

        // Overloaded, the rope will not take the looter; the tackle takes the load.
        let (mut w, top, foot) = shaft();
        let rope = give(&mut w, ItemKind::Rope);
        w.detach(rope);
        w.structures[top.0 as usize].rope = Some(rope);
        load(&mut w, crate::carry::Burden::Overloaded);
        let target = InteractionTarget::Structure(foot);
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.player().pos.level, 1, "too much to climb with");
        give(&mut w, ItemKind::BlockAndTackle);
        fresh(&mut w);
        let (before, stamina) = (w.turn(), w.player().stamina);
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.player().pos.level, 0);
        assert_eq!(w.turn() - before, 20);
        assert_eq!(w.player().stamina, stamina - 1);
    }

    fn light_up(w: &mut World) {
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .unwrap();
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
    }

    #[test]
    fn a_mirror_under_a_door_shows_what_waits_beyond_by_your_own_light() {
        let rows: &[&str] = &["##########", "#@+......#", "#.#......#", "##########"];
        let mut w = World::from_rows(rows, Background::Thief, 2);
        let mirror = give(&mut w, ItemKind::HandMirror);
        w.spawn_actor(ActorKind::BoneWalker, at(1, 4, 1)).unwrap();
        w.spawn_actor(ActorKind::BoneWalker, at(1, 5, 2)).unwrap();
        w.spawn_actor(ActorKind::Ghoul, at(1, 8, 1)).unwrap();
        let line = |events: &[Event]| {
            events
                .iter()
                .filter_map(|e| match e {
                    Event::Message(m) => Some(m.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ")
        };
        // In the dark it shows dark.
        let events = w.perform(Action::UseItem(mirror));
        assert!(line(&events).contains("dark"), "{}", line(&events));
        light_up(&mut w);
        let events = w.perform(Action::UseItem(mirror));
        let said = line(&events);
        assert!(said.contains("2 bone-walkers"), "{said}");
        assert!(!said.contains("ghoul"), "{said}");
        assert!(w
            .actors()
            .all(|(_, a)| a.mind.state != crate::ai::State::Hunting));
        // Away from the door there is nothing to look under.
        w.player_mut().pos = at(1, 1, 2);
        let before = w.turn();
        w.perform(Action::UseItem(mirror));
        assert_eq!(w.turn(), before);
    }

    #[test]
    fn the_finch_falls_quiet_by_gas_in_the_floor_and_dies_in_a_cloud() {
        let rows: &[&str] = &["##########", "#@.......#", "##########"];
        let mut w = World::from_rows(rows, Background::Thief, 2);
        give(&mut w, ItemKind::CagedFinch);
        w.add_trap(TrapKind::ChokingGas, at(1, 5, 1), 1);
        let quiet = |events: &[Event]| {
            events
                .iter()
                .filter(|e| matches!(e, Event::Message(m) if m.contains("stopped singing")))
                .count()
        };
        let mut heard = 0;
        heard += quiet(&w.perform(Action::Move(Dir8::E)));
        assert_eq!(heard, 0, "three tiles off, it sings");
        heard += quiet(&w.perform(Action::Move(Dir8::E)));
        assert_eq!(heard, 1, "two tiles short of it, it stops");
        heard += quiet(&w.perform(Action::Wait));
        assert_eq!(heard, 1, "once");
        // In gas, the bird dies.
        let now = w.turn();
        let here = w.player().pos;
        w.clouds.push(crate::trap::Cloud {
            kind: TrapKind::ChokingGas,
            pos: here,
            until: now + 10,
            spent: false,
        });
        w.perform(Action::Wait);
        assert!(!w.carries(ItemKind::CagedFinch));
    }

    #[test]
    fn a_parted_rope_falls_to_the_foot_and_splices_whole() {
        let (mut w, top, foot) = shaft();
        let rope = give(&mut w, ItemKind::Rope);
        w.detach(rope);
        w.structures[top.0 as usize].rope = Some(rope);
        w.cut_rope(foot);
        assert!(!w.rope_at(foot));
        let parted = w.levels[1]
            .cell(30, 30)
            .unwrap()
            .items
            .iter()
            .copied()
            .find(|i| w.item(*i).kind == ItemKind::PartedRope)
            .expect("the lengths lie at the foot");
        w.player_mut().pos = at(1, 30, 30);
        w.perform(Action::Interact(
            InteractionTarget::Item(parted),
            Interaction::Take,
        ));
        assert!(w.carries(ItemKind::PartedRope));
        let mut tries = 0;
        while w.carries(ItemKind::PartedRope) {
            let before = w.turn();
            w.perform(Action::UseItem(parted));
            assert_eq!(w.turn() - before, 10);
            tries += 1;
            assert!(tries < 30);
        }
        assert_eq!(w.item(parted).kind, ItemKind::Rope);
    }

    #[test]
    fn the_smith_beats_rusted_iron_into_spikes() {
        let bg = Background::Warrior;
        let mut w = World::new_practice(11, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(3000);
        w.no_wandering = true;
        let blade = give(&mut w, ItemKind::Sword);
        w.items[blade.0 as usize].quality = Some(crate::entity::Quality {
            material: crate::entity::Material::Iron,
            condition: crate::entity::Condition::Rusted,
        });
        assert!(w.fit_for_spikes(blade));
        let good = give(&mut w, ItemKind::Dagger);
        assert!(!w.fit_for_spikes(good));
        let posts: Vec<GridPos> = w
            .structures()
            .filter(|(_, s)| {
                s.kind == StructureKind::CampFolk(crate::camp::Trader::Smith) && !s.gone
            })
            .map(|(_, s)| s.pos)
            .collect();
        let spot = posts
            .iter()
            .flat_map(|post| {
                Dir8::ALL.into_iter().map(move |d| {
                    let (dx, dy) = d.delta();
                    post.offset(dx, dy)
                })
            })
            .find(|p| {
                let mut probe = w.clone();
                probe.player_mut().pos = *p;
                w.is_passable(*p) && probe.person_in_reach(crate::camp::Trader::Smith)
            })
            .expect("somewhere to stand at the smith's");
        w.player_mut().pos = spot;
        w.refresh_sight();
        let spikes = w.carried_count(ItemKind::Spikes);
        let purse = w.funds();
        let events = w.perform(Action::Deal(Deal::Spikes(blade)));
        let said: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect();
        assert!(!w.carried_items().contains(&blade), "{said:?}");
        assert_eq!(w.carried_count(ItemKind::Spikes), spikes + 6);
        assert_eq!(w.funds(), purse - crate::camp::SPIKE_FEE);
    }
}
