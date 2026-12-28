//! A named rival's announced journey. The actors use the normal scheduler,
//! encounters, wounds and death drops. Each follows the same trail, including
//! both ends of each stair, even when the looter has gone ahead.
use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::faction::{Standing, WORK_TURNS};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::raids::{expedition_lines as lines, rules, tell, Outcome};
use crate::{Event, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expeditions {
    // Keyed by the live gang, not the camp rival.
    parties: BTreeMap<usize, Journey>,
    // A once-open way may be closed when the looter sets out.
    cancelled: Vec<usize>,
    // Successful digs not already counted in Rival::opened.
    pub(crate) digs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Journey {
    rival: usize,
    room: usize,
    path: Vec<GridPos>,
    next: BTreeMap<ActorId, usize>,
    phase: Phase,
    // Fleeing beyond sight is not the same as dying.
    escaped: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    Marching,
    Digging,
    Beaten,
    Stopped,
    Done(Outcome),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lines {
    setting_out: String,
    bound: String,
    descending: String,
    working: String,
    beaten: String,
    stopped: String,
    beaten_home: String,
    lost: String,
    failed: String,
    partial: String,
    full: String,
}

impl World {
    pub(crate) fn completed_rival_digs(&self) -> u32 {
        self.rivals.iter().map(|r| r.opened).sum::<u32>() + self.expeditions.digs
    }

    /// Live gang and intended room, both indices in this field.
    pub fn expedition_gangs(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.expeditions.parties.iter().map(|(&g, j)| (g, j.room))
    }

    pub(crate) fn expedition_committed(&self, r: usize) -> bool {
        self.expeditions.parties.values().any(|j| j.rival == r)
            || self.expeditions.cancelled.contains(&r)
    }

    /// The camp and the crew must agree on who carries the lantern after
    /// the previous leader changes sides or falls.
    pub(crate) fn pass_lantern(&mut self, g: usize, member: ActorId) {
        let name = self
            .crew_member_name(g, member)
            .unwrap_or(&self.gangs[g].hurt_name)
            .to_owned();
        let crew = &self.gangs[g];
        if let Some(r) = self
            .rivals
            .iter_mut()
            .find(|r| r.name == crew.name && r.leader == crew.leader_name)
        {
            r.leader = name.clone();
        }
        self.gangs[g].leader = member;
        self.gangs[g].leader_name = name.clone();
        self.actors[member.0 as usize].kind = ActorKind::GangLeader;
        self.actors[member.0 as usize].name = name;
    }

    pub(crate) fn expedition_member(&self, id: ActorId) -> bool {
        self.procession_member(id)
            || self
                .expeditions
                .parties
                .keys()
                .any(|&g| self.gangs[g].members.contains(&id))
    }

    pub(crate) fn expedition_destination(&self, g: usize) -> Option<String> {
        let j = self.expeditions.parties.get(&g)?;
        Some(self.march_line(j.rival, j.room, &lines().bound))
    }

    pub(crate) fn expedition_escape(&mut self, g: usize) {
        if let Some(j) = self.expeditions.parties.get_mut(&g) {
            j.escaped += 1;
        }
    }

    fn march_line(&self, r: usize, n: usize, line: &str) -> String {
        let crew = &self.rivals[r];
        tell(line, &crew.name, &crew.leader, &self.destination(n))
    }

    /// Called only on reaching the field. A save in camp has a plan but
    /// no actors, a save on the road already has the actors and their pace.
    pub(crate) fn start_expeditions(&mut self, events: &mut Vec<Event>) {
        for (r, n) in self.raids.plans.clone() {
            if self.rivals[r].lost || self.expedition_committed(r) {
                continue;
            }
            if let Some(path) = self.expedition_route(n) {
                if self.muster_expedition(r, n, path) {
                    events.push(Event::Message(self.march_line(r, n, &lines().setting_out)));
                    continue;
                }
            }
            self.raids.plans.remove(&r);
            self.expeditions.cancelled.push(r);
            self.report_raid(self.march_line(r, n, &lines().stopped), events);
        }
    }

    fn muster_expedition(&mut self, r: usize, room: usize, path: Vec<GridPos>) -> bool {
        let Some(&start) = path.first() else {
            return false;
        };
        let crew = &self.rivals[r];
        if self.rival_in_field(crew) || crew.members < rules().minimum_party {
            return false;
        }
        let want = crew.members as usize;
        let mut places = Vec::new();
        // Keep clear of the line of march, the signpost and other parties.
        for ring in 0..=3i32 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let p = start.offset(dx, dy);
                    if dx.abs().max(dy.abs()) == ring
                        && Some(p) != self.camp.trailhead
                        && !path[1..].contains(&p)
                        && self.creature_can_enter(p)
                        && crate::path::line_clear((start.x, start.y), (p.x, p.y), |x, y| {
                            self.blocks_sight(GridPos::new(start.level, x, y))
                        })
                    {
                        places.push(p);
                    }
                }
            }
            if places.len() >= want {
                break;
            }
        }
        if places.len() < want {
            return false;
        }
        let members: Vec<_> = places
            .into_iter()
            .take(want)
            .map(|p| {
                self.spawn_actor(ActorKind::RivalLooter, p)
                    .expect("free muster cell")
            })
            .collect();
        let g = self.form_looters(&members, Some(r)).expect("a full crew");
        let next = members
            .into_iter()
            .map(|id| (id, usize::from(self.actor(id).pos == start)))
            .collect();
        self.expeditions.parties.insert(
            g,
            Journey {
                rival: r,
                room,
                path,
                next,
                phase: Phase::Marching,
                escaped: 0,
            },
        );
        true
    }

    /// Standard gang AI handles greetings, truce, combat and flight.
    /// Only their choice of work and the way there are special.
    pub(crate) fn expedition_step(
        &mut self,
        g: usize,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let trip = self.expeditions.parties.get(&g)?;
        let (r, n, phase) = (trip.rival, trip.room, trip.phase);
        let leader = self.gangs[g].leader;
        if !matches!(phase, Phase::Marching | Phase::Digging) {
            self.send_off(g);
            return Some(cost::WAIT);
        }
        let members = self.gang_alive(g);
        if members.len() < rules().minimum_party as usize {
            self.end_march(g, Phase::Stopped, events);
            return Some(cost::WAIT);
        }
        if leader == id && phase == Phase::Digging {
            let here = self.actor(id).pos;
            if !self.rooms[n].holds(here) {
                self.end_march(g, Phase::Stopped, events);
                return Some(cost::WAIT);
            }
            self.gangs[g].work += 1;
            if self.gangs[g].work % 8 == 1 {
                self.make_noise(here, 5, Sound::CrowbarPry, id, false, events);
            }
            if self.gangs[g].work >= WORK_TURNS {
                // Credit what they actually get away with on reaching camp.
                // Until then ordinary gang death drops can take it back.
                let (outcome, silver) = self.raid_haul(r, &[here]);
                self.gangs[g].haul += silver;
                self.end_march(g, Phase::Done(outcome), events);
            }
            return Some(cost::WAIT);
        }
        let before = self.actor(id).pos;
        let advanced = self.march_step(g, id, events);
        if leader == id && self.actor(id).alive {
            let here = self.actor(id).pos;
            let trip = &self.expeditions.parties[&g];
            if self.rooms[n].holds(here) && !self.rooms[n].holds(before) {
                // The looter moves before the scheduler runs. Their current
                // position counts even before note_room has run this turn.
                if self.rooms[n].entered || self.rooms[n].holds(self.player().pos) {
                    self.end_march(g, Phase::Beaten, events);
                    return Some(cost::WAIT);
                }
            }
            // Let the file catch up. Holding a stair behind the leader
            // denies them the hands they need to work the lid.
            let gathered = || {
                members
                    .iter()
                    .filter(|&&m| {
                        let p = self.actor(m).pos;
                        p.level == here.level && p.distance(here) <= members.len() as u32
                    })
                    .count()
                    >= rules().minimum_party as usize
            };
            if self.rooms[n].holds(here) && trip.next[&id] >= trip.path.len() && gathered() {
                self.expeditions.parties.get_mut(&g).unwrap().phase = Phase::Digging;
                if self.is_visible(here) {
                    events.push(Event::Message(self.march_line(r, n, &lines().working)));
                }
            } else if advanced {
                self.gangs[g].stuck = 0;
            } else {
                self.gangs[g].stuck += 1;
                if self.gangs[g].stuck >= rules().patience {
                    self.end_march(g, Phase::Stopped, events);
                }
            }
        }
        Some(cost::STEP * rules().march_turns)
    }

    /// Take one physical step. Wait behind the previous member of the
    /// file. A door can be opened, an occupied tile walked around. A
    /// blocked passage or an occupied stair never permits a teleport.
    fn march_step(&mut self, g: usize, id: ActorId, events: &mut Vec<Event>) -> bool {
        let trip = &self.expeditions.parties[&g];
        let gang = &self.gangs[g];
        let here = self.actor(id).pos;
        let mut next = trip.next[&id];
        let limit = if gang.leader == id {
            trip.path.len()
        } else {
            let ahead = gang
                .members
                .iter()
                .copied()
                .take_while(|&m| m != id)
                .filter(|&m| self.actor(m).alive)
                .last()
                .unwrap_or(gang.leader);
            trip.next[&ahead].saturating_sub(1)
        };
        if next >= limit {
            return false;
        }
        let to = trip.path[next];
        if to.level != here.level {
            return false;
        }
        let stair = trip
            .path
            .get(next + 1)
            .copied()
            .filter(|p| p.level != to.level);
        if let Some(foot) = stair.filter(|_| here.is_adjacent(to)) {
            if next + 1 >= limit
                || !self.is_passable(to)
                || !self.is_passable(foot)
                || self.actor_at(to).is_some()
                || self.actor_at(foot).is_some()
                || self.forbidden_threshold(to)
                || self.forbidden_threshold(foot)
                || self.levels[to.level].tile(to.x, to.y).level_change() != Some(1)
                || self.levels[foot.level].tile(foot.x, foot.y).level_change() != Some(-1)
            {
                return false;
            }
            // Step off the foot of the stairs so the looter can follow.
            let aim = trip.path.get(next + 2).copied().unwrap_or(foot);
            let landing = Dir8::ALL
                .into_iter()
                .map(|d| {
                    let (x, y) = d.delta();
                    foot.offset(x, y)
                })
                .filter(|&p| self.creature_can_enter(p))
                .min_by_key(|&p| (p != aim, p.distance(aim)));
            let Some(landing) = landing else {
                return false;
            };
            let seen = self.is_visible(here) && gang.leader == id;
            let (r, n) = (trip.rival, trip.room);
            self.move_creature(id, landing, events);
            if self.actor(id).pos != landing {
                return false;
            }
            self.actor_mut(id).mind.home = landing;
            if seen {
                events.push(Event::Message(self.march_line(r, n, &lines().descending)));
            }
            next += 2 + usize::from(landing == aim);
        } else if here == to {
            next += 1;
        } else if here.is_adjacent(to) && self.creature_can_enter(to) {
            self.move_creature(id, to, events);
            if self.actor(id).pos != to {
                return false;
            }
            next += 1;
        } else {
            // Rejoin a few paces farther on, never beyond the next stair.
            let goal = trip.path[next..limit]
                .iter()
                .copied()
                .take(4)
                .take_while(|p| p.level == here.level)
                .filter(|&p| self.creature_can_enter(p) || self.door_to_open(p).is_some())
                .last()
                .unwrap_or(to);
            let opened = self.door_to_open(to).is_some();
            self.step_toward(id, goal, events);
            let after = self.actor(id).pos;
            if here == after {
                return opened && self.door_to_open(to).is_none();
            }
            let trip = &self.expeditions.parties[&g];
            if let Some(skip) = trip.path[next..limit].iter().position(|&p| p == after) {
                next += skip + 1;
            }
        }
        self.expeditions
            .parties
            .get_mut(&g)
            .unwrap()
            .next
            .insert(id, next);
        true
    }

    fn end_march(&mut self, g: usize, phase: Phase, events: &mut Vec<Event>) {
        let trip = self.expeditions.parties.get_mut(&g).unwrap();
        trip.phase = phase;
        let (r, n) = (trip.rival, trip.room);
        self.raids.plans.remove(&r);
        if self
            .gang_alive(g)
            .iter()
            .any(|&m| self.is_visible(self.actor(m).pos))
        {
            let t = lines();
            let line = match phase {
                Phase::Done(Outcome::Full) => &t.full,
                Phase::Done(Outcome::Partial) => &t.partial,
                Phase::Done(Outcome::Fail) => &t.failed,
                Phase::Beaten => &t.beaten,
                _ => &t.stopped,
            };
            events.push(Event::Message(self.march_line(r, n, line)));
        }
        self.send_off(g);
    }

    /// Settle each crew exactly once. A party still on its way when the
    /// looter goes home finishes offscreen under the old expedition rules.
    /// Already resolved parties never get a second dig or a second haul.
    pub(crate) fn finish_expeditions(
        &mut self,
        visited: &[usize],
        events: &mut Vec<Event>,
    ) -> Vec<usize> {
        let mut settled = std::mem::take(&mut self.expeditions.cancelled);
        for (g, trip) in std::mem::take(&mut self.expeditions.parties) {
            let (r, n) = (trip.rival, trip.room);
            settled.push(r);
            let alive = self.gang_alive(g);
            let left = alive.len() as u8 + trip.escaped;
            let interrupted = matches!(self.standing(g), Standing::Routed | Standing::Foes)
                || left < rules().minimum_party;
            self.rivals[r].members = left;
            self.rivals[r].lost = left < 2;
            for id in alive {
                self.actor_mut(id).alive = false;
            }
            if self.talking == Some(g) {
                self.talking = None;
                self.hailed = None;
            }
            self.crew_home(g, events);
            self.gangs[g].members.clear();
            let line = match trip.phase {
                _ if left == 0 => self.march_line(r, n, &lines().lost),
                Phase::Done(outcome) => {
                    self.rivals[r].haul += self.gangs[g].haul;
                    self.raid_story(r, &self.destination(n), outcome)
                }
                Phase::Beaten => self.march_line(r, n, &lines().beaten_home),
                Phase::Marching if visited.contains(&n) => {
                    self.march_line(r, n, &lines().beaten_home)
                }
                Phase::Marching | Phase::Digging if !interrupted => {
                    self.resolve_plan(r, &[], events);
                    continue;
                }
                _ => self.march_line(r, n, &lines().stopped),
            };
            self.raids.plans.remove(&r);
            self.report_raid(line, events);
        }
        settled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faction::Mood;
    use crate::map::Level;
    use crate::maze::{District, MAZE};
    use crate::tile::{Tile, MOUND_ENTRANCE};

    // A clear moor, a short crypt and one room below it. The player
    // starts beside the same post the crew leaves by.
    fn announced() -> World {
        let mut w = World::empty(17);
        w.no_wandering = true;
        w.levels = vec![Level::new(44, 9); 3];
        w.alarm_x100 = vec![0; 3];
        for (i, l) in w.levels.iter_mut().enumerate() {
            for x in 1..43 {
                for y in 1..8 {
                    l.set_tile(
                        x,
                        y,
                        if i == 0 {
                            Tile::Grass { variant: 0 }
                        } else {
                            Tile::EarthFloor
                        },
                    );
                }
            }
        }
        w.levels[0].set_tile(12, 4, Tile::Mound(MOUND_ENTRANCE));
        w.levels[1].set_tile(12, 4, Tile::StairsUp);
        w.levels[1].set_tile(24, 4, Tile::StairsDown);
        w.levels[2].set_tile(24, 4, Tile::StairsUp);
        let rect = (34, 1, 7, 7);
        w.record_room(MAZE, rect, 1, false);
        w.districts.push(District {
            theme: 0,
            name: "The Vaults".into(),
            tier: 2,
            rect,
            rooms: 1,
            side_crypts: 0,
            lairs: 0,
            steps: 1,
            links: Vec::new(),
            visited: false,
        });
        w.player_mut().pos = GridPos::new(0, 4, 4);
        w.camp.trailhead = Some(w.player().pos);
        let r = w.new_rival().unwrap();
        w.raids.plans.insert(r, 0);
        w.refresh_sight();
        w
    }

    fn marching() -> (World, usize) {
        let mut w = announced();
        assert!(w.rival_afield(1).is_none());
        let mut events = Vec::new();
        w.start_expeditions(&mut events);
        let (g, n) = w.expedition_gangs().next().unwrap();
        assert_eq!(n, 0);
        let crew = &w.rivals[0];
        assert_eq!(w.gangs[g].name, crew.name);
        assert_eq!(w.gangs[g].leader_name, crew.leader);
        assert_eq!(w.gang_alive(g).len(), crew.members as usize);
        assert!(events.iter().any(|e| matches!(e, Event::Message(s)
            if s.contains(&crew.name) && s.contains(&w.destination(n)))));
        w.start_expeditions(&mut events);
        assert_eq!(w.gangs.len(), 1);
        (w, g)
    }

    #[test]
    fn a_named_crew_can_be_hailed_followed_and_reloaded_on_the_road() {
        let (mut w, g) = marching();
        let leader = w.gangs[g].leader;
        assert!(w.is_visible(w.actor(leader).pos));
        w.set_gang_mood(g, Mood::Friendly);
        let mut events = Vec::new();
        assert!(w.hail(leader, &mut events));
        let view = w.parley().unwrap();
        assert!(view.about.contains(&w.destination(0)));
        assert!(view.title.contains(&w.rivals[0].leader));
        w.pass_time(24 * cost::WAIT, &mut events);
        assert_eq!(w.actor(leader).pos.level, 1);
        let saved = postcard::to_allocvec(&w).unwrap();
        let mut loaded: World = postcard::from_bytes(&saved).unwrap();
        let mut replay = Vec::new();
        events.clear();
        w.pass_time(55 * cost::WAIT, &mut events);
        loaded.pass_time(55 * cost::WAIT, &mut replay);
        assert_eq!(events, replay);
        assert_eq!(w.expeditions, loaded.expeditions);
        assert!(w.rooms[0].holds(w.actor(leader).pos));
        assert_eq!(w.expeditions.parties[&g].phase, Phase::Digging);
        assert!(w
            .gang_alive(g)
            .iter()
            .all(|&m| w.actor(m).pos.level == MAZE));
        for id in w.gang_alive(g) {
            assert_ne!(w.actor(id).pos, GridPos::new(MAZE, 24, 4));
        }
    }

    #[test]
    fn the_looter_can_race_the_crew_and_spoil_the_dig() {
        let (mut w, g) = marching();
        w.pass_time(cost::WAIT, &mut Vec::new());
        assert_eq!(w.standing(g), Standing::Unmet);
        w.player_mut().pos = GridPos::new(MAZE, 35, 3);
        w.note_room(&mut Vec::new());
        w.player_mut().pos = w.camp.trailhead.unwrap();
        w.pass_time(120 * cost::WAIT, &mut Vec::new());
        assert_eq!(w.expeditions.parties[&g].phase, Phase::Beaten);
        assert_eq!(w.completed_rival_digs(), 0);
        let mut events = Vec::new();
        w.rivals_turn(&[], &[0], &mut events);
        assert_eq!(w.rivals[0].haul, 0);
        assert!(!w.rivals[0].lost);
        assert!(w.raid_news()[0].contains("footprints"));
        assert!(!w.resolve_plan(0, &[], &mut events));
    }

    #[test]
    fn a_rout_or_defeat_at_the_post_cancels_the_raid() {
        for killed in [false, true] {
            let (mut w, g) = marching();
            if killed {
                for id in w.gang_alive(g) {
                    w.actor_mut(id).alive = false;
                }
            } else {
                w.send_off(g);
            }
            let mut events = Vec::new();
            w.rivals_turn(&[], &[], &mut events);
            assert!(w.expedition_gangs().next().is_none());
            assert_eq!(w.rivals[0].lost, killed);
            assert_eq!(w.rivals[0].haul, 0);
            assert_eq!(w.raid_news().len(), 1);
            assert!(!w.resolve_plan(0, &[], &mut events));
            assert_eq!(w.rival_afield(1).is_none(), killed);
        }
    }

    #[test]
    fn a_namesake_in_the_field_does_not_take_the_announced_crews_place() {
        let mut w = announced();
        let other = w.spawn_gang(GridPos::new(1, 16, 5), 3).unwrap();
        w.gangs[other].name = w.rivals[0].name.clone();
        w.gangs[other].leader_name = "Another leader".to_string();
        w.start_expeditions(&mut Vec::new());
        let (g, _) = w.expedition_gangs().next().unwrap();
        assert_ne!(other, g);
        assert_eq!(w.gangs[g].leader_name, w.rivals[0].leader);
    }

    #[test]
    fn holding_the_stair_behind_the_leader_denies_the_dig() {
        let (mut w, g) = marching();
        let leader = w.gangs[g].leader;
        for _ in 0..80 {
            w.pass_time(cost::WAIT, &mut Vec::new());
            if w.actor(leader).pos.level == MAZE {
                break;
            }
        }
        assert_eq!(w.actor(leader).pos.level, MAZE);
        w.player_mut().pos = GridPos::new(MAZE, 24, 4);
        w.pass_time(140 * cost::WAIT, &mut Vec::new());
        assert_eq!(w.expeditions.parties[&g].phase, Phase::Stopped);
        assert_eq!(w.completed_rival_digs(), 0);
        assert_eq!(w.gangs[g].work, 0);
    }

    #[test]
    fn a_hired_leader_stays_with_the_looter_and_cannot_take_a_second_raid() {
        use crate::burglars::{Page, Partner};
        use crate::dialogue::Next;
        use crate::Action;
        let (mut w, g) = marching();
        let leader = w.gangs[g].leader;
        assert_eq!(w.some_rival(), None);
        w.set_gang_mood(g, Mood::Friendly);
        w.gangs[g].standing = Standing::Friends;
        w.talking = Some(g);
        w.earn(300, &mut Vec::new());
        let crew = Partner::Crew(g);
        let join = w
            .burglar_page(crew, Page::Hire, "")
            .unwrap()
            .replies
            .into_iter()
            .find_map(|r| match r.next {
                Next::Act(a @ Action::BargainWith(..)) => Some(a),
                _ => None,
            })
            .unwrap();
        w.perform(join);
        assert!(w.hand_of(leader).is_some());
        assert_ne!(w.gangs[g].leader, leader);
        assert_eq!(w.rivals[0].leader, w.gangs[g].leader_name);
        assert_ne!(w.rivals[0].leader, w.actor(leader).name);
        assert_eq!(w.some_rival(), None);
        w.send_off(g);
        w.finish_expeditions(&[], &mut Vec::new());
        assert_eq!(w.some_rival(), Some(0));
        assert!(w.actor(leader).alive);
    }

    #[test]
    fn a_closed_mouth_stops_the_crew_instead_of_skipping_a_level() {
        let (mut w, g) = marching();
        w.levels[0].set_tile(12, 4, Tile::Pillar);
        w.pass_time(120 * cost::WAIT, &mut Vec::new());
        assert_eq!(w.expeditions.parties[&g].phase, Phase::Stopped);
        assert_eq!(w.actor(w.gangs[g].leader).pos.level, 0);
        assert!(w.raids.plans.is_empty());
        w.rivals_turn(&[], &[], &mut Vec::new());
        assert_eq!(w.rivals[0].haul, 0);
    }

    #[test]
    fn a_live_dig_settles_only_once_even_if_the_looter_visits_afterwards() {
        let (mut w, g) = marching();
        w.pass_time(80 * cost::WAIT, &mut Vec::new());
        assert_eq!(w.expeditions.parties[&g].phase, Phase::Digging);
        let seed = (0..1000)
            .find(|&seed| {
                w.play_rng = crate::rng::Rng::new(seed);
                w.raid_outcome() == Outcome::Partial
            })
            .unwrap();
        w.play_rng = crate::rng::Rng::new(seed);
        w.pass_time(80 * cost::WAIT, &mut Vec::new());
        assert_eq!(
            w.expeditions.parties[&g].phase,
            Phase::Done(Outcome::Partial)
        );
        let hauled = w.gangs[g].haul;
        assert!(hauled > 0);
        assert!(w.marks().iter().any(|m| m.chalk && w.rooms[0].holds(m.pos)));
        let mut events = Vec::new();
        w.rivals_turn(&[], &[0], &mut events);
        assert_eq!(w.rivals[0].haul, hauled);
        assert_eq!(w.completed_rival_digs(), 1);
        assert!(!w.rivals[0].lost);
        assert_eq!(w.raid_news().len(), 1);
        assert!(!w.resolve_plan(0, &[], &mut events));
        assert!(w.finish_expeditions(&[], &mut events).is_empty());
        assert_eq!(w.rivals[0].haul, hauled);
    }
}
