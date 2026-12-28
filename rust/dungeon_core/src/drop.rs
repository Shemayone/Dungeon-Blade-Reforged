//! Falling, and the ways narrow enough to fall from.
//!
//! A [`Tile::Chasm`] has no floor: whoever goes into it comes down on the
//! first level below that has one at the same place. In a lower cairn
//! it is a pit beside the bridge, with a way back onto it. The crossing is a
//! [`Tile::Span`], one tile wide, of stone or of planks. Creeping along it
//! asks for nothing but time. Walking out onto it asks for one check of
//! Dodge, running for a harder one; a load, a wound and the dark all count.
//! Coming up a little short costs a turn on hands and knees. Coming up well
//! short, it is down to Brawn to hang on. Planks do not bear a burdened
//! looter at all.
//!
//! A blow taken out there asks for the same again, and what the looter
//! hits or shoves can go over the side as easily.

use crate::actor::ActorId;
use crate::carry::Burden;
use crate::check::{self, Difficulty, Modifier};
use crate::engines::{rules, words};
use crate::entity::ItemLocation;
use crate::geom::GridPos;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::schedule::TURN;
use crate::tile::Tile;
use crate::trap::TrapKind;
use crate::world::{Event, World};
use crate::wound::Location;

/// How somebody goes out over a chasm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Footing {
    Creep,
    Walk,
    Run,
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    fn tile_at(&self, at: GridPos) -> Tile {
        self.levels
            .get(at.level)
            .map_or(Tile::Void, |l| l.tile(at.x, at.y))
    }

    pub fn is_chasm(&self, at: GridPos) -> bool {
        self.tile_at(at) == Tile::Chasm
    }

    pub fn is_span(&self, at: GridPos) -> bool {
        matches!(self.tile_at(at), Tile::Span { .. })
    }

    /// The first floor straight below a place, whatever stands on it.
    pub fn floor_under(&self, at: GridPos) -> Option<GridPos> {
        (at.level + 1..self.levels.len())
            .take_while(|level| Some(*level) != self.camp.level)
            .map(|level| GridPos { level, ..at })
            .find(|p| self.tile_at(*p) != Tile::Chasm)
    }

    /// Where somebody who goes over the side at a place comes to rest.
    fn landing(&self, at: GridPos) -> Option<GridPos> {
        let foot = self.floor_under(at)?;
        let free = |p: GridPos| {
            self.is_passable(p) && self.actor_at(p).is_none() && self.player().pos != p
        };
        // Out of the middle of a pool it is some way to dry ground.
        (0..=10i32).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| dx.abs().max(dy.abs()) == r)
                .map(|(dx, dy)| foot.offset(dx, dy))
                .find(|p| free(*p))
        })
    }

    /// Walking at a chasm: how deep it is, and no step.
    pub(crate) fn at_the_edge(&self, at: GridPos) -> Option<Event> {
        if !self.is_chasm(at) {
            return None;
        }
        let floors = if self.is_lower_cairn_level(at.level) {
            1
        } else {
            self.floor_under(at)?.level - at.level
        };
        let (one, more) = &words().edge;
        Some(Event::Message(if floors == 1 {
            one.clone()
        } else {
            more.replace("{floors}", &floors.to_string())
        }))
    }

    fn balance_modifiers(&self) -> Vec<Modifier> {
        let mut out = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            out.push(Modifier::new("wounds", -hurt));
        }
        out.extend(self.burden_modifier());
        if self.sight().brightness(self.player().pos) == 0 || self.blinded() {
            out.push(Modifier::new("darkness", -3));
        }
        out.extend(self.nailed_soles());
        out
    }

    /// The looter has set foot on a way over a chasm.
    pub(crate) fn step_out(&mut self, from: GridPos, how: Footing, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let Tile::Span { plank } = self.tile_at(here) else {
            return;
        };
        let burden = self.burden();
        if plank && burden != Burden::Unburdened {
            say(events, &words().plank_bends);
            self.hang_on(true, events);
            self.open_chasm(here, events);
            return;
        }
        // The one check is for the first step out; a runner makes it with
        // every step.
        let first = !self.is_span(from);
        let difficulty = match how {
            Footing::Creep if burden.can_creep_stone() => return,
            Footing::Creep | Footing::Walk if !first => return,
            Footing::Creep | Footing::Walk => Difficulty::Easy,
            Footing::Run => Difficulty::Hard,
        };
        if first {
            say(events, &words().steps_out);
        }
        self.keep_footing(difficulty, events);
    }

    fn keep_footing(&mut self, difficulty: Difficulty, events: &mut Vec<Event>) {
        let modifiers = self.balance_modifiers();
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            difficulty,
            modifiers,
        );
        let (ok, bad) = (
            result.success,
            result.fumble || result.target - result.total >= 3,
        );
        events.push(Event::Check(result));
        if ok {
            return;
        }
        if bad {
            self.hang_on(false, events);
        } else {
            say(events, &words().wavers);
            self.player_mut().next_time += TURN;
        }
    }

    /// Over the side, and hanging by the hands, or not. Where the way
    /// itself is going, holding on puts the looter back where they can stand.
    fn hang_on(&mut self, breaking: bool, events: &mut Vec<Event>) {
        let mut modifiers = Vec::new();
        modifiers.extend(self.burden_modifier());
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Brawn,
            Difficulty::Standard,
            modifiers,
        );
        let held = result.success;
        events.push(Event::Check(result));
        let here = self.player().pos;
        let firm = crate::geom::Dir8::ALL.into_iter().find_map(|d| {
            let (dx, dy) = d.delta();
            let p = here.offset(dx, dy);
            (self.is_passable(p) && self.actor_at(p).is_none()).then_some(p)
        });
        if held && (!breaking || firm.is_some()) {
            say(events, &words().grips);
            let p = self.player_mut();
            p.stamina = (p.stamina - rules().span.grip_stamina).max(0);
            p.next_time += TURN;
            if let Some(to) = firm.filter(|_| breaking) {
                p.pos = to;
                events.push(Event::ActorMoved {
                    actor: ActorId::PLAYER,
                    from: here,
                    to,
                });
            }
            return;
        }
        say(events, &words().slips);
        self.fall(events);
    }

    /// Keep the looter under the bridge at the same map coordinates. Mark
    /// the hole beside it, so crossing again doesn't trigger a floor trap.
    fn cairn_pit(&mut self, from: GridPos) -> Option<usize> {
        let can_climb = crate::geom::Dir8::ALL.into_iter().any(|d| {
            let (dx, dy) = d.delta();
            let p = from.offset(dx, dy);
            self.is_passable(p) && self.actor_at(p).is_none()
        });
        if !can_climb {
            return None;
        }
        let pit = crate::stamp::DIR4
            .into_iter()
            .map(|(dx, dy)| from.offset(dx, dy))
            .find(|&p| self.is_chasm(p))?;
        let id = self
            .traps
            .iter()
            .position(|t| t.pos == pit && t.is_open_pit())
            .unwrap_or_else(|| self.add_trap(TrapKind::Pit, pit, self.tier_at(pit)));
        self.traps[id].sprung = true;
        self.traps[id].found = true;
        Some(id)
    }

    /// The looter goes down to the first floor below or into the pit.
    pub(crate) fn fall(&mut self, events: &mut Vec<Event>) {
        let from = self.player().pos;
        let (to, floors) = if self.is_lower_cairn_level(from.level) && self.is_span(from) {
            self.in_pit = self.cairn_pit(from);
            if !self.in_pit() {
                // Both ends are occupied. Scramble back up the same way
                // at the usual cost instead of requiring an impossible step.
                self.player_mut().next_time += crate::trap::PIT_CLIMB_TURNS as u64 * TURN;
            }
            (from, 1)
        } else if let Some(to) = self.landing(from) {
            (to, to.level - from.level)
        } else {
            return;
        };
        let wet = self
            .floor_under(from)
            .is_some_and(|p| self.tile_at(p) == Tile::Water { deep: true });
        for a in &mut self.actors {
            a.grabbing = false;
        }
        if to != from {
            self.player_mut().pos = to;
            events.push(Event::LevelChanged { down: true });
        }
        let t = words();
        let far = if floors == 1 {
            t.storey.clone()
        } else {
            t.storeys.replace("{floors}", &floors.to_string())
        };
        let (one, more) = &t.falls;
        say(
            events,
            &match (wet, floors) {
                (true, _) => t.falls_wet.replace("{floors}", &far),
                (false, 1) => one.clone(),
                _ => more.replace("{floors}", &floors.to_string()),
            },
        );
        self.make_noise(to, 7, Sound::BodyFall, ActorId::PLAYER, true, events);
        if wet {
            self.put_out_lights();
            self.is_soaked(crate::bushcraft::swimming().cold);
        }
        self.refresh_sight();
        let harm = rules().fall.harm[floors.min(4) - 1];
        if !self.falls_soft(events) {
            self.trap_harm(
                TrapKind::Cracked,
                if wet { harm / 2 } else { harm },
                Location::Legs,
                false,
                events,
            );
            self.last_harm = "a fall".into();
        }
        if to == from {
            // The landing itself cannot knock the looter off the bridge again.
            self.engines.rocked.retain(|&id| id != ActorId::PLAYER);
        }
        if self.over.is_none() {
            self.add_dread(rules().fall.dread * floors as i32, events);
        }
    }

    /// A creature goes down the same way.
    pub(crate) fn creature_falls(&mut self, id: ActorId, looters: bool, events: &mut Vec<Event>) {
        let from = self.actor(id).pos;
        let (to, floors) = if self.is_lower_cairn_level(from.level) {
            // A survivor spends its turn getting back onto the same ledge.
            (from, 1)
        } else if let Some(to) = self.landing(from) {
            (to, (to.level - from.level) as u32)
        } else {
            return;
        };
        if !looters && self.is_visible(from) {
            let name = self.actor(id).kind.name();
            say(events, &words().creature_falls.replace("{name}", name));
        }
        let actor = &mut self.actors[id.0 as usize];
        actor.grabbing = false;
        actor.next_time += TURN;
        if to != from {
            actor.pos = to;
            events.push(Event::ActorMoved {
                actor: id,
                from,
                to,
            });
        }
        self.make_noise(to, 7, Sound::BodyFall, id, false, events);
        self.hurt_by(id, rules().fall.hits * floors, looters, events);
        if to == from {
            self.engines.rocked.retain(|&other| other != id);
        }
    }

    /// A shove with nothing behind it. True if it went over.
    pub(crate) fn shoved_over(
        &mut self,
        target: ActorId,
        beyond: GridPos,
        events: &mut Vec<Event>,
    ) -> bool {
        let pit = self.is_lower_cairn_level(beyond.level);
        if !self.is_chasm(beyond) || (!pit && self.landing(beyond).is_none()) {
            return false;
        }
        let name = self.actor(target).kind.name();
        say(events, &words().creature_shoved.replace("{name}", name));
        if !pit {
            self.actors[target.0 as usize].pos = beyond;
        }
        self.creature_falls(target, true, events);
        true
    }

    /// Somebody has been hurt. If they are out over a chasm, they may go
    /// over when the blow is done with.
    pub(crate) fn rocked(&mut self, id: ActorId) {
        let at = if id == ActorId::PLAYER {
            self.player().pos
        } else {
            self.actor(id).pos
        };
        if self.is_span(at) && !self.engines.rocked.contains(&id) {
            self.engines.rocked.push(id);
        }
    }

    /// Whoever was hurt on a narrow way keeps their feet, or does not.
    pub(crate) fn topple(&mut self, events: &mut Vec<Event>) {
        for id in std::mem::take(&mut self.engines.rocked) {
            if self.over.is_some() {
                return;
            }
            if id == ActorId::PLAYER {
                if !self.in_pit() && self.is_span(self.player().pos) {
                    say(events, &words().knocked);
                    self.keep_footing(Difficulty::Standard, events);
                }
            } else if self.actor(id).alive
                && self.is_span(self.actor(id).pos)
                && self.play_rng.percent(rules().span.topple)
            {
                self.creature_falls(id, false, events);
            }
        }
    }

    /// The floor of a place goes, and everything on it.
    pub(crate) fn open_chasm(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let Some(foot) = self.floor_under(at) else {
            return;
        };
        self.levels[at.level].set_tile(at.x, at.y, Tile::Chasm);
        self.make_noise(foot, 7, Sound::RubbleFall, ActorId::PLAYER, true, events);
        let lying: Vec<_> = self.levels[at.level]
            .cell(at.x, at.y)
            .map_or(Vec::new(), |c| c.items.clone());
        if !lying.is_empty() && self.is_visible(at) {
            say(events, &words().drops);
        }
        for id in lying {
            self.detach(id);
            self.reattach(id, ItemLocation::Ground(foot), None);
        }
        if self.player().pos == at {
            self.fall(events);
        } else if let Some(id) = self.actor_at(at) {
            self.creature_falls(id, false, events);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::geom::Dir8;
    use crate::map::Level;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn told(events: &[Event]) -> String {
        let mut out = String::new();
        for e in events {
            if let Event::Message(m) = e {
                out.push_str(m);
                out.push(' ');
            }
        }
        out
    }

    /// Two ledges with a chasm eight wide between, a way over it, and the
    /// same chasm in as many floors below as asked for.
    fn gap(floors: usize, plank: bool) -> World {
        let row = "#...................#";
        let edge = "#####################";
        let mut w = World::from_rows(&[edge, row, row, row, edge], Background::Warrior, 9);
        w.levels.truncate(2);
        for level in 1..=floors + 1 {
            if level > 1 {
                let mut l = Level::new(21, 5);
                for y in 1..4 {
                    for x in 1..20 {
                        l.set_tile(x, y, Tile::EarthFloor);
                    }
                }
                w.levels.push(l);
                w.alarm_x100.push(0);
            }
            if level <= floors {
                for y in 1..4 {
                    for x in 6..14 {
                        w.levels[level].set_tile(x, y, Tile::Chasm);
                    }
                }
            }
        }
        for x in 6..14 {
            w.levels[1].set_tile(x, 2, Tile::Span { plank });
        }
        w.no_wandering = true;
        w.player_mut().pos = at(5, 2);
        w.refresh_sight();
        w
    }

    fn lower_gap() -> World {
        let mut w = gap(2, false);
        w.setting.hex = Some(crate::country::map().field(0));
        w.camp.level = Some(3);
        for x in 6..9 {
            w.levels[2].set_tile(x, 2, Tile::Span { plank: false });
        }
        for x in 9..14 {
            for y in 1..4 {
                w.levels[2].set_tile(x, y, Tile::EarthFloor);
            }
        }
        w.player_mut().pos = GridPos::new(2, 6, 2);
        w.refresh_sight();
        w
    }

    #[test]
    fn lower_cairn_falls_leave_a_climb_back_and_the_bridge_can_be_crossed_again() {
        let mut w = lower_gap();
        let span = w.player().pos;
        let bank = span.offset(-1, 0);
        assert_eq!(w.floor_under(span), None);
        assert!(w.at_the_edge(span.offset(0, -1)).is_some());
        w.hand(
            crate::loot::Find::plain(crate::entity::ItemKind::Rope),
            &mut Vec::new(),
        )
        .unwrap();
        let mut events = Vec::new();
        w.fall(&mut events);
        assert!(told(&events).contains(&words().falls.0));
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::LevelChanged { .. })));
        assert_eq!(w.player().pos, span);
        assert!(w.is_passable(span) && w.is_span(span));
        let pit = w.in_pit.unwrap();
        assert!(w.traps[pit].is_open_pit() && w.is_chasm(w.traps[pit].pos));
        assert!(!w.engines.rocked.contains(&ActorId::PLAYER));
        w.player_mut().stamina = 12;
        assert_eq!(w.climb_out(Dir8::N, &mut events), 0);
        assert!(w.in_pit());
        assert!(w.climb_out(Dir8::W, &mut events) > 0);
        assert!(!w.in_pit());
        assert_eq!(w.player().pos, bank);
        assert!(w.is_passable(bank) && !w.is_span(bank));

        w.player_mut().pos = span;
        w.tread(bank, false, &mut events);
        assert!(!w.in_pit(), "the pit is beside the bridge");
        let count = w.traps.len();
        for seed in 0..100 {
            w.play_rng = crate::rng::Rng::new(seed);
            w.step_out(bank, Footing::Run, &mut events);
            if w.in_pit() {
                break;
            }
        }
        assert_eq!(w.in_pit, Some(pit));
        assert_eq!(w.traps.len(), count);
        assert!(w.is_span(span));
    }

    #[test]
    fn a_blocked_lower_bridge_never_requires_an_impossible_climb() {
        let mut w = lower_gap();
        let middle = GridPos::new(2, 7, 2);
        w.player_mut().pos = middle;
        for dx in [-1, 1] {
            w.spawn_actor(ActorKind::Shambler, middle.offset(dx, 0))
                .unwrap();
        }
        let before = w.player().next_time;
        let mut events = Vec::new();
        w.fall(&mut events);
        assert!(told(&events).contains(&words().falls.0));
        assert!(w.player().next_time > before);
        assert_eq!(w.player().pos, middle);
        assert!(!w.in_pit());
        assert!(w.is_passable(middle) && w.is_span(middle));
    }

    #[test]
    fn creatures_shoved_into_lower_pits_take_the_fall_on_their_own_level() {
        let mut w = lower_gap();
        let at = GridPos::new(2, 7, 2);
        let id = w.spawn_actor(ActorKind::Shambler, at).unwrap();
        w.actors[id.0 as usize].extra_hits += rules().fall.hits;
        assert!(w.shoved_over(id, at.offset(0, 1), &mut Vec::new()));
        assert_eq!(w.actor(id).pos, at);
        assert_eq!(w.actor(id).hits_taken, rules().fall.hits);
        assert!(w.actor(id).alive && w.is_passable(at));
        assert!(!w.engines.rocked.contains(&id));
    }

    #[test]
    fn nobody_walks_into_a_chasm_and_the_edge_says_how_deep_it_is() {
        let mut w = gap(3, false);
        let log = told(&w.perform(Action::Move(Dir8::NE)));
        assert_eq!(w.player().pos, at(5, 2));
        assert!(log.contains("3 storeys"), "{log}");
    }

    #[test]
    fn a_way_over_a_drop_is_told_of_before_the_first_step() {
        let mut w = gap(2, false);
        w.region = World::new_region_game(
            3,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
            &mut |_| {},
        )
        .region;
        w.player_mut().pos = at(4, 2);
        let hint = crate::hints::words().first(crate::hints::First::Bridge);
        let heard = |events: &[Event]| {
            events
                .iter()
                .any(|e| matches!(e, Event::Hint(t) if t == hint))
        };
        assert!(heard(&w.perform(Action::Move(Dir8::E))));
        let events = w.perform(Action::Move(Dir8::E));
        assert!(!heard(&events), "once");
        assert!(told(&events).contains(&words().steps_out));
    }

    #[test]
    fn creeping_over_is_safe_and_running_is_not() {
        let falls = |act: fn(Dir8) -> Action| {
            (0..60)
                .filter(|seed| {
                    let mut w = gap(1, false);
                    w.play_rng = crate::rng::Rng::new(*seed);
                    for _ in 0..12 {
                        w.player_mut().stamina = 12;
                        if w.player().pos.level == 1 && w.player().pos.x < 14 {
                            w.perform(act(Dir8::E));
                        }
                    }
                    w.player().pos.level > 1
                })
                .count()
        };
        let (creep, walk, run) = (
            falls(Action::Sneak),
            falls(Action::Move),
            falls(Action::Run),
        );
        println!("falls out of 60: creeping {creep}, walking {walk}, running {run}");
        assert_eq!(creep, 0);
        assert!(walk <= 6, "{walk} walked off it");
        assert!(run > 2 * walk && run >= 10, "{run} ran off it");
    }

    #[test]
    fn planks_break_under_a_load() {
        let mut w = gap(1, true);
        w.perform(Action::Sneak(Dir8::E));
        assert_eq!(w.player().pos, at(6, 2), "they bear a light looter");
        let mut w = gap(1, true);
        while w.burden() == Burden::Unburdened {
            assert!(w
                .hand(
                    crate::loot::Find::plain(crate::entity::ItemKind::Pickaxe),
                    &mut Vec::new()
                )
                .is_some());
        }
        let log = told(&w.perform(Action::Sneak(Dir8::E)));
        assert!(log.contains("will not hold you"), "{log}");
        assert!(w.is_chasm(at(6, 2)));
        assert_ne!(w.player().pos, at(6, 2));
    }

    #[test]
    fn a_fall_goes_past_every_open_floor_and_hurts_more_the_further_it_is() {
        for floors in 1..=4 {
            let mut w = gap(floors, false);
            w.player_mut().pos = at(8, 2);
            let mut events = Vec::new();
            w.fall(&mut events);
            assert_eq!(w.player().pos.level, floors + 1);
            assert!(events.contains(&Event::LevelChanged { down: true }));
            let hurt = w.player().health.penalty() > 0 || w.over.is_some();
            assert!(hurt || floors == 1, "{}", told(&events));
        }
    }

    #[test]
    fn water_at_the_bottom_takes_half() {
        let harm = |wet: bool| {
            let mut w = gap(2, false);
            if wet {
                for y in 1..4 {
                    for x in 6..14 {
                        w.levels[3].set_tile(x, y, Tile::Water { deep: true });
                    }
                }
            }
            w.player_mut().pos = at(8, 2);
            let mut events = Vec::new();
            w.fall(&mut events);
            told(&events)
        };
        assert!(harm(false).contains("for 9"), "{}", harm(false));
        assert!(harm(true).contains("for 4"), "{}", harm(true));
    }

    #[test]
    fn a_shove_sends_the_dead_over_the_side() {
        let mut w = gap(2, false);
        let id = w.spawn_actor(ActorKind::BoneWalker, at(5, 1)).unwrap();
        w.player_mut().pos = at(4, 1);
        let mut events = Vec::new();
        assert!(w.shoved_over(id, at(6, 1), &mut events));
        assert_eq!(w.actor(id).pos.level, 3);
        assert!(!w.actor(id).alive, "{}", told(&events));
    }

    #[test]
    fn what_lies_on_a_floor_that_goes_lies_at_the_bottom() {
        let mut w = gap(2, false);
        let coin = w
            .put(
                crate::loot::Find::plain(crate::entity::ItemKind::Coins),
                ItemLocation::Ground(at(9, 2)),
            )
            .unwrap();
        w.open_chasm(at(9, 2), &mut Vec::new());
        assert_eq!(
            w.item(coin).location,
            ItemLocation::Ground(GridPos::new(3, 9, 2))
        );
    }

    #[test]
    fn a_blow_out_there_may_send_either_side_over() {
        let (mut looter, mut dead) = (0, 0);
        for seed in 0..80 {
            let mut w = gap(1, false);
            w.play_rng = crate::rng::Rng::new(seed);
            w.player_mut().pos = at(8, 2);
            let id = w.spawn_actor(ActorKind::Shambler, at(9, 2)).unwrap();
            w.rocked(ActorId::PLAYER);
            w.rocked(id);
            w.topple(&mut Vec::new());
            looter += i32::from(w.player().pos.level > 1);
            dead += i32::from(w.actor(id).pos.level > 1);
        }
        assert!((1..40).contains(&looter), "{looter}");
        assert!((10..50).contains(&dead), "{dead}");
    }
}
