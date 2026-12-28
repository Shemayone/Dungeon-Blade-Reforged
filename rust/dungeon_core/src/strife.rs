//! The dead against the living who are not the looter.
//!
//! A gang after its own tomb, an expedition on the march and a scavenger
//! are meat to whatever is awake down here, as the looter is. A creature
//! goes for the nearest of the living it can see ([`World::prey_of`]), and
//! they stand and fight it ([`World::stands_its_ground`]). Whoever is
//! nearer has the worst of it, so a looter can lead one into the other,
//! slip by while they are busy, or strike down what a gang is fighting and
//! be thanked for it ([`World::came_to_help`]).
//!
//! The cult's people walk among the dead unharmed, and spirits, lords and
//! what guards a door keep to the looter. Blows here roll on streams of
//! their own ([`World::lot`]), not on the world's dice.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::Modifier;
use crate::combat;
use crate::faction::{Band, Standing};
use crate::fight::Blow;
use crate::geom::GridPos;
use crate::noise::{loud, Sound};
use crate::world::{Event, World};
use crate::wound::{self, Hurt};

/// How near a creature comes before a gang drops its work and goes to it.
pub const RALLY: u32 = 5;
/// The chance in a hundred that a crew on the march halts to let something
/// that is after it come on. Not all of them: a file never stands for good.
pub const HALT: u32 = 75;
/// What stone turns of a blow that is not a pick's.
const STONE: i32 = 3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    turns_on: Vec<String>,
    turns_on_one: Vec<String>,
    stands: Vec<String>,
    hurt: Vec<String>,
    leader_falls: Vec<String>,
    breaks: Vec<String>,
    helped: Vec<String>,
    helped_one: Vec<String>,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/strife.ron")).expect("data/text/strife.ron")
});

/// Whether a kind of creature goes for anybody living, and not only for
/// the looter.
fn preys(kind: ActorKind) -> bool {
    use ActorKind::*;
    matches!(
        kind,
        RatPack
            | GraveBeetle
            | BoneWalker
            | Shambler
            | Ghoul
            | BogDead
            | CryptSpider
            | NicheLurker
            | Wight
            | BoneHeap
            | RisenLooter
            | BarrowHound
            | BarrowBowman
            | CairnWalker
            | PyreDead
            | Oathman
    )
}

impl World {
    /// Whether this is one of the living that the dead go for: a rival
    /// looter of any gang, or a scavenger.
    fn is_prey(&self, id: ActorId) -> bool {
        self.actor(id).alive
            && self
                .gang_of(id)
                .is_some_and(|g| self.gangs[g].band != Band::Cult)
    }

    /// Up, about, and nobody's servant.
    fn on_the_prowl(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        a.alive
            && !a.freed
            && preys(a.kind)
            && !matches!(a.mind.state, State::Dormant | State::Fleeing)
            && !self.necro_servant(id)
            && !self.necro_shrouded(id)
            && self.sorcery.bound_dead.is_none_or(|(b, _)| b != id)
    }

    /// The nearest of the living, other than the looter, that a creature
    /// can see and would go for.
    pub fn prey_of(&self, id: ActorId) -> Option<ActorId> {
        if self.gangs.is_empty() || !self.on_the_prowl(id) {
            return None;
        }
        let actor = self.actor(id);
        let stats = actor.kind.stats()?;
        let here = actor.pos;
        let dark = stats.sight.min(self.sight_reach(here.level));
        let light = stats.sight_of_light.min(self.sight_reach(here.level));
        let posted = actor.mind.state == State::Guarding;
        self.gangs
            .iter()
            .filter(|g| g.band != Band::Cult)
            // A gang carries its lantern, and a scavenger does without.
            .flat_map(|g| {
                let lit = g.band == Band::Looters || self.ambient_light(here.level) > 0;
                g.members.iter().map(move |m| (*m, lit))
            })
            .filter(|(m, lit)| {
                let at = self.actor(*m).pos;
                let far = here.distance(at) as i32;
                self.actor(*m).alive
                    && at.level == here.level
                    && far <= if *lit { light } else { dark }
                    && (*lit || !stats.traits.drawn_to_light)
                    && (!posted || far <= 1)
                    && (stats.traits.water_bound == 0
                        || at.distance(actor.mind.home) as i32 <= stats.traits.water_bound as i32)
                    && self.in_plain_view(here, at)
            })
            .map(|(m, _)| m)
            .min_by_key(|m| (here.distance(self.actor(*m).pos), m.0))
    }

    /// A creature that is awake goes for the living in its way. `sees` is
    /// whether it sees the looter, who comes first if they are as near.
    pub(crate) fn strife_turn(
        &mut self,
        id: ActorId,
        sees: bool,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        if self.actor(id).grabbing {
            return None;
        }
        let prey = self.prey_of(id)?;
        let (here, there) = (self.actor(id).pos, self.actor(prey).pos);
        let state = self.actor(id).mind.state;
        let looter = self.player().pos;
        if state == State::Hunting
            && sees
            && looter.level == here.level
            && here.distance(looter) <= here.distance(there)
        {
            return None;
        }
        if here.is_adjacent(there) {
            self.strife_blow(id, prey, events);
            return Some(cost::STEP);
        }
        let spent = self.step_toward(id, there, events)?;
        if state != State::Hunting {
            // It goes to where it saw them, looks about, and goes home.
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.state = State::Investigating;
            mind.last_known = Some(there);
            mind.heard = 0;
            mind.arrived_at = None;
            if state != State::Investigating && self.is_visible(here) {
                let alone = self.lone(prey);
                let lines = if alone {
                    &WORDS.turns_on_one
                } else {
                    &WORDS.turns_on
                };
                self.strife_says(lines, id, prey, events);
            }
        }
        Some(spent)
    }

    /// One of a gang has something to fight before anything else: what is
    /// beside them, and then what is after one of them.
    pub(crate) fn stands_its_ground(
        &mut self,
        id: ActorId,
        g: usize,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let standing = self.standing(g);
        if standing == Standing::Routed || !self.is_prey(id) {
            return None;
        }
        let here = self.actor(id).pos;
        let foes = standing == Standing::Foes;
        // One who is at the looter's throat stays there.
        if foes && here.is_adjacent(self.player().pos) {
            return None;
        }
        let threat = self
            .actors()
            .filter(|(m, a)| {
                a.pos.level == here.level
                    && a.pos.distance(here) <= RALLY
                    && self.on_the_prowl(*m)
                    && self.in_plain_view(here, a.pos)
                    && self.prey_of(*m).is_some_and(|p| self.gang_of(p) == Some(g))
            })
            .map(|(m, a)| (a.pos.distance(here), m))
            .min()
            .map(|(_, m)| m)?;
        let there = self.actor(threat).pos;
        if here.is_adjacent(there) {
            self.strife_blow(id, threat, events);
            return Some(cost::STEP);
        }
        // Nobody on their own goes looking for it, nobody in the middle of
        // a talk or a fight turns away from that, and a crew on the march
        // keeps its file.
        if foes || standing == Standing::Parley || self.lone(id) {
            return None;
        }
        if self.expedition_member(id) {
            return self.lot(id, 7).percent(HALT).then_some(cost::WAIT);
        }
        let first = id == self.gangs[g].leader && here.distance(there) == RALLY;
        let spent = self.walk_creature_toward(id, there, events);
        if first && self.is_visible(here) {
            self.strife_says(&WORDS.stands, threat, id, events);
        }
        Some(spent)
    }

    /// A blow between a creature and one of the living, either way about.
    fn strife_blow(&mut self, id: ActorId, foe: ActorId, events: &mut Vec<Event>) {
        let (Some(me), Some(them)) = (self.combat_stats(id), self.combat_stats(foe)) else {
            return;
        };
        let (from, to) = (self.actor(id).pos, self.actor(foe).pos);
        self.make_noise(from, loud::FIGHT, Sound::Swing, id, false, events);
        if to.x != from.x {
            self.actors[id.0 as usize].facing_right = to.x > from.x;
        }
        let mut dice = self.lot(id, 5);
        let roll = combat::roll_attack(
            &mut dice,
            String::new(),
            vec![Modifier::new("Attack", me.attack)],
            them.defence,
        );
        let seen = self.is_visible(from) || self.is_visible(to);
        // It is shown and not written down: the log is for the looter's own.
        let slot = seen.then(|| self.record_strike(id, foe, Blow::Strike, &roll, events));
        if !roll.hit {
            return;
        }
        let armour = if me.traits.ignores_armour {
            0
        } else {
            them.armour
        };
        let stone = if them.traits.stone { STONE } else { 0 };
        let dealt = me.damage + 2 * roll.degrees as i32 - armour - stone;
        let hits = match wound::classify(dealt, them.threshold) {
            Hurt::None => 0,
            Hurt::Graze(_) | Hurt::Light => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => them.hits,
        };
        let victim = self.is_prey(foe);
        self.hurt_by(foe, hits, false, events);
        if let Some(slot) = slot {
            slot.creature(self, events);
        }
        if victim && hits >= 2 && self.actor(foe).alive && self.is_visible(to) {
            self.strife_says(&WORDS.hurt, id, foe, events);
        }
    }

    /// The looter has struck down something that was at one of the living.
    pub(crate) fn came_to_help(&mut self, fallen: ActorId, events: &mut Vec<Event>) {
        let a = self.actor(fallen);
        if a.alive || !preys(a.kind) {
            return;
        }
        let at = a.pos;
        let Some((id, g)) = self.gangs.iter().enumerate().find_map(|(g, gang)| {
            let open = matches!(gang.standing, Standing::Unmet | Standing::Parley);
            if gang.band == Band::Cult || !open {
                return None;
            }
            gang.members
                .iter()
                .find(|m| self.actor(**m).alive && self.actor(**m).pos.is_adjacent(at))
                .map(|m| (*m, g))
        }) else {
            return;
        };
        let lines = if self.lone(id) {
            &WORDS.helped_one
        } else {
            &WORDS.helped
        };
        self.strife_says(lines, fallen, id, events);
        self.shift_regard(g, 1);
        self.crew_rescued(g, id, events);
        self.make_truce(g);
    }

    /// The leader of a gang falls to something that is not the looter.
    pub(crate) fn leader_lost(&self, id: ActorId, events: &mut Vec<Event>) {
        if self.is_visible(self.actor(id).pos) {
            self.strife_says(&WORDS.leader_falls, id, id, events);
        }
    }

    /// A gang has had enough of it.
    pub(crate) fn gang_breaks(&self, one: ActorId, events: &mut Vec<Event>) {
        self.strife_says(&WORDS.breaks, one, one, events);
    }

    /// One who is out here by themselves.
    fn lone(&self, id: ActorId) -> bool {
        self.gang_of(id)
            .is_some_and(|g| self.gangs[g].band == Band::Scavenger)
    }

    fn strife_says(&self, lines: &[String], beast: ActorId, who: ActorId, events: &mut Vec<Event>) {
        let Some(g) = self.gang_of(who) else { return };
        let gang = &self.gangs[g];
        let line = crate::faction::pick(&mut self.lot(beast, 6), lines);
        let person = if self.lone(who) || self.actor(who).name == gang.leader_name {
            gang.leader_name.clone()
        } else {
            format!("one of {}", gang.name)
        };
        let mut line = line
            .replace("{beast}", self.actor(beast).kind.name())
            .replace("{who}", &person)
            .replace("{gang}", &gang.name);
        if let Some(first) = line.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        events.push(Event::Message(line));
    }

    /// For the test scripts: who is at whom, by kind and place.
    pub fn strife_line(&self) -> String {
        let at = |p: GridPos| format!("{},{}", p.x, p.y);
        self.actors()
            .filter_map(|(id, a)| {
                let prey = self.actor(self.prey_of(id)?);
                Some(format!(
                    "{} {} after {} {}",
                    a.kind.name(),
                    at(a.pos),
                    prey.kind.name(),
                    at(prey.pos)
                ))
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::faction::Mood;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    /// A long hall with the looter in a closet off the end of it, and a
    /// gang of `size` at `x`.
    fn hall(seed: u64, size: u32, x: i32) -> (World, usize) {
        let rows: &[&str] = &[
            "##############################",
            "#..#.........................#",
            "#@.#.........................#",
            "#..#.........................#",
            "##############################",
        ];
        let mut w = World::from_rows(rows, Background::Warrior, seed);
        w.no_wandering = true;
        let g = w.spawn_gang(at(x, 2), size).expect("room for a gang");
        w.gangs[g].goal = None;
        (w, g)
    }

    /// Puts the looter in the hall itself, to see what goes on.
    fn come_out(w: &mut World, x: i32) {
        w.player_mut().pos = at(x, 1);
        w.refresh_sight();
    }

    fn beast(w: &mut World, kind: ActorKind, x: i32) -> ActorId {
        let id = w.spawn_actor(kind, at(x, 2)).unwrap();
        let mind = &mut w.actors[id.0 as usize].mind;
        mind.state = State::Idle;
        mind.rest = State::Idle;
        mind.home = at(x, 2);
        id
    }

    fn wait(w: &mut World, turns: u32) -> Vec<Event> {
        (0..turns).flat_map(|_| w.perform(Action::Wait)).collect()
    }

    fn messages(events: &[Event]) -> Vec<&str> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_dead_and_a_gang_fight_out_of_sight_of_the_looter() {
        let (mut fell, mut lost) = (0, 0);
        for seed in 0..12 {
            let (mut w, g) = hall(seed, 3, 14);
            let kind = if seed % 2 == 0 {
                ActorKind::BoneWalker
            } else {
                ActorKind::Ghoul
            };
            let dead = [22, 24, 26].map(|x| beast(&mut w, kind, x));
            let events = wait(&mut w, 40);
            // Nobody writes down what the looter does not see.
            assert!(messages(&events)
                .iter()
                .all(|m| !m.contains("falls") && !m.contains("Diggers")));
            assert!(!events.iter().any(|e| matches!(e, Event::Strike(_))));
            fell += dead.iter().filter(|d| !w.actor(**d).alive).count();
            lost += 3 - w.gang_alive(g).len();
            // None of it is laid at the looter's door.
            assert_eq!(w.repute(), 0);
        }
        assert!(fell >= 12, "{fell} of 36 dead fell");
        assert!((1..=24).contains(&lost), "{lost} of 36 looters fell");
    }

    #[test]
    fn a_creature_goes_for_whoever_is_nearer() {
        let (mut w, g) = hall(3, 2, 20);
        let ghoul = beast(&mut w, ActorKind::Ghoul, 13);
        come_out(&mut w, 8);
        w.actors[ghoul.0 as usize].mind.state = State::Hunting;
        // The looter is as near as any of them, and comes first.
        assert!(w.strife_turn(ghoul, true, &mut Vec::new()).is_none());
        w.actors[ghoul.0 as usize].pos = at(16, 2);
        let mut events = Vec::new();
        assert!(w.strife_turn(ghoul, true, &mut events).is_some());
        assert_eq!(w.actor(ghoul).pos.x, 17, "towards the gang");
        assert!(w.prey_of(ghoul).is_some_and(|p| w.gang_of(p) == Some(g)));
        // It is still after the looter when they are done with.
        assert_eq!(w.actor(ghoul).mind.state, State::Hunting);
    }

    #[test]
    fn who_is_let_alone() {
        let (mut w, g) = hall(4, 2, 20);
        let shambler = beast(&mut w, ActorKind::Shambler, 14);
        assert!(w.prey_of(shambler).is_some());
        // The dead at rest, and those bound to somebody's will.
        w.actors[shambler.0 as usize].mind.state = State::Dormant;
        assert_eq!(w.prey_of(shambler), None);
        w.actors[shambler.0 as usize].mind.state = State::Idle;
        w.sorcery.bound_dead = Some((shambler, u64::MAX));
        assert_eq!(w.prey_of(shambler), None);
        w.sorcery.bound_dead = None;
        // One set to guard a place leaves it for nobody.
        w.actors[shambler.0 as usize].mind.state = State::Guarding;
        assert_eq!(w.prey_of(shambler), None);
        w.actors[shambler.0 as usize].mind.state = State::Idle;
        // The cult's people walk among the dead.
        w.gangs[g].band = Band::Cult;
        assert_eq!(w.prey_of(shambler), None);
        // And lords, spirits and the like have eyes for the looter only.
        w.gangs[g].band = Band::Looters;
        let others = [ActorKind::BarrowLord, ActorKind::Wraith, ActorKind::Boar];
        for (kind, x) in others.into_iter().zip(15..) {
            let other = beast(&mut w, kind, x);
            assert_eq!(w.prey_of(other), None, "{kind:?}");
        }
    }

    #[test]
    fn a_gang_in_sight_is_told_of_and_shown_but_fills_no_log_with_dice() {
        let (mut w, _) = hall(6, 3, 18);
        beast(&mut w, ActorKind::Shambler, 26);
        come_out(&mut w, 12);
        w.gangs[0].standing = Standing::Truce;
        let events = wait(&mut w, 14);
        let said = messages(&events);
        assert!(said.iter().any(|m| m.contains("The shambler")), "{said:?}");
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Strike(s) if s.attacker.id != ActorId::PLAYER)));
        assert!(!events.iter().any(|e| matches!(e, Event::Attack(_))));
    }

    #[test]
    fn striking_down_what_is_at_a_gang_is_remembered_once() {
        let (mut w, g) = hall(7, 3, 20);
        w.gangs[g].mood = Some(Mood::Wary);
        let mut thanked = 0;
        for _ in 0..2 {
            let ghoul = beast(&mut w, ActorKind::Ghoul, 19);
            w.actors[ghoul.0 as usize].alive = false;
            let mut events = Vec::new();
            w.came_to_help(ghoul, &mut events);
            thanked += messages(&events).len();
        }
        assert_eq!(thanked, 1);
        assert_eq!(w.repute(), 1);
        assert_eq!(w.standing(g), Standing::Truce);
        // A gang that is at war with the looter owes them nothing.
        w.gangs[g].standing = Standing::Foes;
        let ghoul = beast(&mut w, ActorKind::Ghoul, 19);
        w.actors[ghoul.0 as usize].alive = false;
        w.came_to_help(ghoul, &mut Vec::new());
        assert_eq!((w.repute(), w.standing(g)), (1, Standing::Foes));
    }

    #[test]
    fn a_creature_goes_home_when_there_is_nobody_left_to_eat() {
        let (mut w, g) = hall(8, 1, 18);
        let wight = beast(&mut w, ActorKind::Wight, 26);
        for _ in 0..60 {
            w.perform(Action::Wait);
            if w.gang_alive(g).is_empty() {
                break;
            }
        }
        assert!(w.gang_alive(g).is_empty(), "one digger is no match for it");
        assert_ne!(w.actor(wight).pos, at(26, 2));
        // It looks about for a good while first.
        wait(&mut w, 100);
        assert_eq!(w.actor(wight).pos, at(26, 2));
        assert_eq!(w.actor(wight).mind.state, State::Idle);
    }
}
