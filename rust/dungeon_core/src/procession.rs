//! A camp rival's trip to an actual first-floor burial. The current leg,
//! destination and stragglers persist. Occupancy can change during a
//! conversation or a fight, so the actors find their next steps afresh.
use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::entity::{OpenState, StructureId, StructureKind};
use crate::faction::WORK_TURNS;
use crate::field::{CRYPTS, SURFACE};
use crate::gen::MoundState;
use crate::geom::{Dir8, GridPos};
use crate::loot::TombState;
use crate::noise::Sound;
use crate::raids;
use crate::{Event, World};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct March(Option<Outing>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Outing {
    rival: usize,
    gang: usize,
    mound: usize,
    phase: Phase,
    // At the trail, or fled beyond sight. The dead do not count.
    escaped: u8,
    // A real attempt has its own report, including on failure.
    attempted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    Outbound,
    AtMouth,
    Below,
    Returning,
    Home,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    nearby: u32,
    muster: i32,
    gather: u32,
    spacing: u32,
    strike_every: u32,
    loudness: i32,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/procession.ron",
        include_str!("../../../data/procession.ron"),
        |source| {
            let r: Rules = ron::from_str(source).map_err(|e| e.to_string())?;
            if r.nearby == 0
                || r.muster <= 0
                || r.gather == 0
                || r.spacing == 0
                || r.strike_every == 0
                || r.loudness <= 0
            {
                return Err(
                    "data/procession.ron needs positive distances, work intervals and volume"
                        .into(),
                );
            }
            Ok(r)
        },
    )
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    depart: String,
    going: String,
    muster: String,
    below: String,
    working: String,
    back: String,
    risen: String,
    home: String,
    blocked: String,
    lost: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/procession.ron",
        include_str!("../../../data/text/procession.ron"),
        |source| ron::from_str(&crate::text::fill(source)).map_err(|e| e.to_string()),
    )
});

fn foot(mouth: GridPos) -> GridPos {
    GridPos {
        level: CRYPTS,
        ..mouth
    }
}

fn around(p: GridPos) -> impl Iterator<Item = GridPos> {
    Dir8::ALL.into_iter().map(move |d| {
        let (x, y) = d.delta();
        p.offset(x, y)
    })
}

impl World {
    /// A gang on its way home is still committed until the player returns.
    pub(crate) fn marching_rival(&self) -> Option<usize> {
        self.crews.march.0.map(|t| t.rival)
    }

    pub(crate) fn procession_member(&self, id: ActorId) -> bool {
        self.crews
            .march
            .0
            .is_some_and(|t| self.gangs[t.gang].members.contains(&id))
    }

    pub(crate) fn procession_headcount(&self) -> usize {
        self.crews.march.0.map_or(0, |t| {
            self.gangs[t.gang]
                .members
                .iter()
                .filter(|&&m| self.actor(m).alive)
                .count()
        })
    }

    pub(crate) fn procession_escape(&mut self, g: usize) {
        if let Some(t) = self.crews.march.0.as_mut().filter(|t| t.gang == g) {
            t.escaped += 1;
        }
    }

    fn outing_words(&self, trip: Outing, line: &str) -> String {
        let gang = &self.gangs[trip.gang];
        raids::tell(
            line,
            &gang.name,
            &gang.leader_name,
            &self.mound_place(trip.mound),
        )
    }

    pub(crate) fn procession_note(&self) -> Option<String> {
        let t = self.crews.march.0?;
        let line = match t.phase {
            _ if self.procession_headcount() == 0 && t.escaped == 0 => &WORDS.lost,
            _ if self.standing(t.gang) == crate::faction::Standing::Routed => &WORDS.blocked,
            Phase::Outbound => &WORDS.going,
            Phase::AtMouth => &WORDS.muster,
            Phase::Below if self.gangs[t.gang].work > 0 => &WORDS.working,
            Phase::Below => &WORDS.below,
            Phase::Returning => &WORDS.back,
            Phase::Home => &WORDS.home,
        };
        Some(self.outing_words(t, line))
    }

    pub(crate) fn procession_destination(&self, g: usize) -> Option<String> {
        self.crews.march.0.filter(|t| t.gang == g)?;
        self.procession_note()
    }

    fn witnessed(&self, trip: Outing, line: &str, events: &mut Vec<Event>) {
        if self
            .gang_alive(trip.gang)
            .iter()
            .any(|&a| self.is_visible(self.actor(a).pos))
        {
            events.push(Event::Message(self.outing_words(trip, line)));
        }
    }

    /// Check only fixed ground at planning time. The regular movement
    /// code handles doors, moving obstacles, wards, traps and step sounds.
    fn crew_way(&self, from: GridPos, goal: GridPos) -> bool {
        if from.level != goal.level {
            return false;
        }
        from.is_adjacent(goal)
            || crate::path::first_step(
                (from.x, from.y),
                (goal.x, goal.y),
                crate::ai::PATH_LIMIT,
                |x, y| {
                    let p = GridPos::new(from.level, x, y);
                    self.levels[p.level].tile(x, y).level_change().is_none()
                        && !self.reserved_entrance(p)
                        && (self.is_passable(p) || self.door_to_open(p).is_some())
                },
            )
            .is_some()
    }

    fn crew_capstone(&self, at: GridPos) -> Option<StructureId> {
        self.levels[at.level]
            .cell(at.x, at.y)?
            .structures
            .iter()
            .copied()
            .find(|&s| {
                let st = self.structure(s);
                !st.gone && st.kind == StructureKind::Capstone && st.state == OpenState::Closed
            })
    }

    fn crew_stair(&self, mound: usize) -> bool {
        let p = self.mounds[mound].0;
        !self.keeper_sealed(mound)
            && self.levels[SURFACE].tile(p.x, p.y).level_change() == Some(1)
            && self.levels[CRYPTS].tile(p.x, p.y).level_change() == Some(-1)
            && self.is_passable(foot(p))
            && !self.forbidden_threshold(p)
            && !self.forbidden_threshold(foot(p))
    }

    fn crew_lid(&self, id: StructureId) -> bool {
        let s = self.structure(id);
        !s.gone
            && !s.hidden
            && s.state == OpenState::Closed
            && matches!(
                s.kind,
                StructureKind::Sarcophagus | StructureKind::Coffin | StructureKind::Chest
            )
            && s.burial.is_some_and(|b| b.state != TombState::Plundered)
    }

    /// Prefer a short walk to a small cairn. Within each group keep
    /// rival_targets' order, including earlier claims and favoured ground.
    fn crew_pitch(&self, r: usize, trail: GridPos) -> Option<(usize, StructureId)> {
        let mut mounds = self.rival_targets(r);
        mounds.sort_by_key(|&m| {
            let p = self.mounds[m].0;
            (
                trail.distance(p) > RULES.nearby,
                self.mound_info(m).is_some_and(|info| info.size != 0),
            )
        });
        let lids: Vec<_> = self
            .structures()
            .filter(|&(id, s)| {
                s.pos.level == CRYPTS
                    && self.crew_lid(id)
                    && !self
                        .gangs
                        .iter()
                        .any(|gang| gang.goal == Some(id) || gang.given_up.contains(&id))
            })
            .map(|(id, s)| (self.zone_at(s.pos), id, s.pos))
            .collect();
        for m in mounds {
            let (mouth, state) = self.mounds[m];
            if state == MoundState::Collapsed
                || !self.crew_stair(m)
                || (!self.is_passable(mouth) && self.crew_capstone(mouth).is_none())
            {
                continue;
            }
            let zone = self.zone_at(mouth);
            let stair = foot(mouth);
            let lid = lids
                .iter()
                .filter(|&&(z, _, _)| z == zone)
                .filter(|&&(_, _, at)| {
                    around(stair).any(|p| {
                        self.is_passable(p)
                            && self.levels[CRYPTS].tile(p.x, p.y).level_change().is_none()
                            && self.crew_way(p, at)
                    })
                })
                .min_by_key(|&&(_, id, at)| (at.distance(stair), id.0));
            if let Some(&(_, goal, _)) = lid {
                if self.crew_way(trail, mouth) {
                    return Some((m, goal));
                }
            }
        }
        None
    }

    pub(crate) fn start_procession(&mut self, r: usize, events: &mut Vec<Event>) -> bool {
        let (Some(trail), Some(crew)) = (self.camp.trailhead, self.rivals.get(r)) else {
            return false;
        };
        if self.crews.march.0.is_some()
            || self.levels.len() <= CRYPTS
            || trail.level != SURFACE
            || self.camp.level == Some(CRYPTS)
            || crew.lost
            || crew.members < raids::rules().minimum_party
            || usize::from(crew.members) > self.open_crew_places()
            || crew.home >= self.mounds.len()
            || self.expedition_committed(r)
            || self.raids.plans.contains_key(&r)
            || self.rival_in_field(crew)
        {
            return false;
        }
        let Some((mound, goal)) = self.crew_pitch(r, trail) else {
            return false;
        };
        let mouth = self.mounds[mound].0;
        let want = crew.members as usize;
        let radius = RULES.muster;
        let mut places: Vec<_> = (-radius..=radius)
            .flat_map(|x| (-radius..=radius).map(move |y| trail.offset(x, y)))
            .filter(|&p| p != trail && self.creature_can_enter(p) && self.in_plain_view(trail, p))
            .collect();
        places.sort_by_key(|p| (p.distance(trail), p.distance(mouth)));
        if places.len() < want {
            return false;
        }
        let members: Vec<_> = places
            .into_iter()
            .take(want)
            .map(|p| {
                self.spawn_actor(ActorKind::RivalLooter, p)
                    .expect("free trail cell")
            })
            .collect();
        let g = self.form_looters(&members, Some(r)).expect("a full crew");
        self.gangs[g].goal = Some(goal);
        self.share_the_trail(g);
        let trip = Outing {
            rival: r,
            gang: g,
            mound,
            phase: Phase::Outbound,
            escaped: 0,
            attempted: false,
        };
        self.crews.march.0 = Some(trip);
        events.push(Event::Message(self.outing_words(trip, &WORDS.depart)));
        true
    }

    /// A bought-out claim or stolen prize sends the survivors back by
    /// the real stair, even when some have yet to make the descent.
    pub(crate) fn recall_procession(&mut self, g: usize) -> bool {
        let Some(t) = self.crews.march.0.as_mut().filter(|t| t.gang == g) else {
            return false;
        };
        if t.phase != Phase::Home {
            t.phase = Phase::Returning;
        }
        let gang = &mut self.gangs[g];
        gang.goal = None;
        gang.work = 0;
        gang.stuck = 0;
        true
    }

    /// Whichever partner lifts a shared lid, it ends this outing.
    pub(crate) fn procession_dug(&mut self, g: usize) {
        if let Some(t) = self.crews.march.0.as_mut().filter(|t| t.gang == g) {
            t.attempted = true;
            self.recall_procession(g);
        }
    }

    /// Like the maze expeditions, use a single stair action between
    /// neighbouring landings. Never occupy the stair the player needs.
    fn crew_cross(
        &mut self,
        trip: Outing,
        id: ActorId,
        aim: GridPos,
        events: &mut Vec<Event>,
    ) -> bool {
        let mouth = self.mounds[trip.mound].0;
        let here = self.actor(id).pos;
        let down = here.level == SURFACE;
        let (entry, exit) = if down {
            (mouth, foot(mouth))
        } else {
            (foot(mouth), mouth)
        };
        if !here.is_adjacent(entry)
            || !self.crew_stair(trip.mound)
            || !self.is_passable(mouth)
            || self.actor_at(entry).is_some()
            || self.actor_at(exit).is_some()
        {
            return false;
        }
        let landing = around(exit)
            .filter(|&p| self.creature_can_enter(p) && self.crew_way(p, aim))
            .min_by_key(|p| p.distance(aim));
        let Some(to) = landing else {
            return false;
        };
        let shown = self.is_visible(here) || self.is_visible(to);
        self.move_creature(id, to, events);
        if self.actor(id).pos != to || !self.actor(id).alive {
            return false;
        }
        self.actor_mut(id).mind.home = to;
        if id == self.gangs[trip.gang].leader {
            if down {
                self.crews.march.0.as_mut().unwrap().phase = Phase::Below;
                self.gangs[trip.gang].work = 0;
            }
            if shown {
                let line = if down { &WORDS.below } else { &WORDS.risen };
                events.push(Event::Message(self.outing_words(trip, line)));
            }
        }
        true
    }

    fn crew_home_step(&mut self, trip: Outing, id: ActorId, events: &mut Vec<Event>) {
        let Some(trail) = self.camp.trailhead else {
            return;
        };
        let here = self.actor(id).pos;
        if here.is_adjacent(trail) {
            // A straggler can still be hailed. Only the leader answers
            // for the party and calls off an unanswered parley.
            if self.gangs[trip.gang].leader == id && self.procession_headcount() > 1 {
                return;
            }
            self.procession_escape(trip.gang);
            self.actor_mut(id).alive = false;
            if self.gang_alive(trip.gang).is_empty() {
                self.crews.march.0.as_mut().unwrap().phase = Phase::Home;
                if self.is_visible(here) {
                    events.push(Event::Message(self.outing_words(trip, &WORDS.home)));
                }
            }
            return;
        }
        let destination = if here.level == CRYPTS {
            foot(self.mounds[trip.mound].0)
        } else {
            trail
        };
        if here.is_adjacent(destination) {
            self.crew_cross(trip, id, trail, events);
        } else {
            self.step_toward(id, destination, events);
        }
    }

    fn crew_waited(&mut self, trip: Outing, events: &mut Vec<Event>) {
        let g = trip.gang;
        self.gangs[g].stuck += 1;
        if self.gangs[g].stuck >= raids::rules().patience {
            self.witnessed(trip, &WORDS.blocked, events);
            self.recall_procession(g);
        }
    }

    // Shared progress on the actual stone means that an interrupted dig
    // leaves useful work for another crew or the player's own pick.
    fn crew_pick(&mut self, trip: Outing, stone: StructureId, hands: u32, events: &mut Vec<Event>) {
        let st = &mut self.structures[stone.0 as usize];
        if st.work_total == 0 {
            st.work_total = if st.base_turns > 0 {
                st.base_turns
            } else {
                crate::task::Job::BreakCapstone.spec().base_turns
            };
        }
        let before = st.work_done;
        st.work_done = (before + hands).min(st.work_total);
        let broken = st.work_done == st.work_total;
        let at = st.pos;
        let leader = self.gangs[trip.gang].leader;
        if broken {
            if self
                .task
                .as_ref()
                .is_some_and(|task| task.target == Some(stone))
            {
                self.task = None;
            }
            self.remove_structure(stone);
            self.make_noise(
                at,
                RULES.loudness,
                Sound::CapstoneCrack,
                leader,
                false,
                events,
            );
            if self.is_visible(at) {
                self.refresh_sight();
            }
        } else if before == 0 || before / RULES.strike_every != st.work_done / RULES.strike_every {
            self.make_noise(at, RULES.loudness, Sound::PickStrike, leader, false, events);
        }
    }

    fn crew_work_lid(&mut self, trip: Outing, goal: StructureId, events: &mut Vec<Event>) {
        let g = trip.gang;
        let leader = self.gangs[g].leader;
        let work = self.gangs[g].work;
        if work == 0 {
            self.witnessed(trip, &WORDS.working, events);
        }
        let hands = self.compact_help(g, goal);
        self.gangs[g].work += 1 + hands;
        if work == 0 || work / RULES.strike_every != self.gangs[g].work / RULES.strike_every {
            self.make_noise(
                self.actor(leader).pos,
                RULES.loudness,
                Sound::CrowbarPry,
                leader,
                false,
                events,
            );
        }
        if self.gangs[g].work >= WORK_TURNS {
            self.plunder(g, goal, events);
            self.procession_dug(g);
        }
    }

    /// Gang AI owns conversations, fighting, morale and flight. This
    /// replaces only peaceful work for the single party on a known trip.
    pub(crate) fn procession_step(
        &mut self,
        g: usize,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let trip = self.crews.march.0.filter(|t| t.gang == g)?;
        let pace = cost::STEP * raids::rules().march_turns;
        if matches!(trip.phase, Phase::Returning | Phase::Home) {
            self.crew_home_step(trip, id, events);
            return Some(pace);
        }
        let live = self.gang_alive(g);
        let minimum = raids::rules().minimum_party as usize;
        let goal = self.gangs[g].goal.filter(|&s| self.crew_lid(s));
        let Some(goal) = goal.filter(|_| live.len() >= minimum && !self.keeper_sealed(trip.mound))
        else {
            self.witnessed(trip, &WORDS.blocked, events);
            self.recall_procession(g);
            return Some(cost::WAIT);
        };
        let leader = self.gangs[g].leader;
        let here = self.actor(id).pos;
        let mouth = self.mounds[trip.mound].0;
        let lid = self.structure(goal).pos;
        if id != leader {
            let lead = self.actor(leader).pos;
            if here.level == lead.level {
                if here.distance(lead) > RULES.spacing {
                    self.step_toward(id, lead, events);
                }
            } else if here.is_adjacent(mouth) {
                self.crew_cross(trip, id, lid, events);
            } else {
                self.step_toward(id, mouth, events);
            }
            return Some(pace);
        }
        let target = if here.level == SURFACE { mouth } else { lid };
        if !here.is_adjacent(target) {
            // A ward or a grasp can stop a step even when A* found a way.
            self.step_toward(id, target, events);
            if self.actor(id).pos == here {
                self.crew_waited(trip, events);
            } else {
                self.gangs[g].stuck = 0;
            }
            return Some(pace);
        }
        let hands = live
            .iter()
            .filter(|&&m| {
                let p = self.actor(m).pos;
                p.level == here.level && p.distance(here) <= live.len() as u32
            })
            .count();
        if hands < minimum {
            self.crew_waited(trip, events);
        } else if here.level == CRYPTS {
            self.gangs[g].stuck = 0;
            self.crew_work_lid(trip, goal, events);
        } else if self.gangs[g].work < RULES.gather {
            if trip.phase == Phase::Outbound {
                self.crews.march.0.as_mut().unwrap().phase = Phase::AtMouth;
                self.witnessed(trip, &WORDS.muster, events);
            }
            self.gangs[g].stuck = 0;
            self.gangs[g].work += 1;
        } else if let Some(stone) = self.crew_capstone(mouth) {
            self.crew_pick(trip, stone, hands as u32, events);
        } else if self.crew_cross(trip, id, lid, events) {
            self.gangs[g].stuck = 0;
            return Some(pace);
        } else {
            self.crew_waited(trip, events);
        }
        Some(cost::WAIT)
    }

    /// Settle the one real attempt. Leaving the field early never creates
    /// a dig offscreen and a returning team cannot roll for a second one.
    pub(crate) fn finish_procession(&mut self, events: &mut Vec<Event>) -> Option<usize> {
        let trip = self.crews.march.0.take()?;
        let (r, g) = (trip.rival, trip.gang);
        let live = self.gang_alive(g);
        let left = live.len() as u8 + trip.escaped;
        self.rivals[r].members = left;
        self.rivals[r].lost = left < 2;
        if left > 0 {
            self.rivals[r].haul += self.gangs[g].haul;
        }
        if left == 0 || !trip.attempted {
            let line = if left == 0 {
                &WORDS.lost
            } else {
                &WORDS.blocked
            };
            self.report_raid(self.outing_words(trip, line), events);
        }
        self.crew_home(g, events);
        for id in live {
            self.actor_mut(id).alive = false;
        }
        if self.talking == Some(g) {
            self.talking = None;
            self.hailed = None;
        }
        self.gangs[g].goal = None;
        self.gangs[g].members.clear();
        Some(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faction::Standing;
    use crate::map::Level;
    use crate::tile::{Tile, MOUND_ENTRANCE};
    use crate::{Background, Burial, Rank};

    const TRAIL: GridPos = GridPos::new(SURFACE, 4, 5);
    const MOUTH: GridPos = GridPos::new(SURFACE, 21, 5);
    const LID: GridPos = GridPos::new(CRYPTS, 27, 5);

    // Pillars force a real detour on the surface. The lid is behind a
    // closed door downstairs. Nothing else can open it in this fixture.
    fn pitch() -> (World, StructureId, StructureId) {
        let mut w = World::empty(17);
        w.no_wandering = true;
        w.levels = vec![Level::new(32, 14); 2];
        w.alarm_x100 = vec![0; 2];
        for x in 1..31 {
            for y in 1..13 {
                let ground = if x == 11 && y < 10 {
                    Tile::Pillar
                } else {
                    Tile::Grass { variant: 0 }
                };
                w.levels[SURFACE].set_tile(x, y, ground);
            }
        }
        for x in 18..30 {
            for y in 2..10 {
                w.levels[CRYPTS].set_tile(
                    x,
                    y,
                    if x == 24 && y != 5 {
                        Tile::Pillar
                    } else {
                        Tile::EarthFloor
                    },
                );
                w.levels[CRYPTS].set_zone(x, y, 1);
            }
        }
        w.levels[SURFACE].set_tile(MOUTH.x, MOUTH.y, Tile::Mound(MOUND_ENTRANCE));
        w.levels[SURFACE].set_zone(MOUTH.x, MOUTH.y, 1);
        w.levels[CRYPTS].set_tile(MOUTH.x, MOUTH.y, Tile::StairsUp);
        w.mounds.push((MOUTH, MoundState::Sealed));
        let stone = w.spawn_structure(StructureKind::Capstone, MOUTH);
        w.spawn_structure(StructureKind::Door, GridPos::new(CRYPTS, 24, 5));
        let tomb = w.spawn_structure(StructureKind::Coffin, LID);
        w.bury(tomb, Burial::new(Rank::Freeholder, 1, TombState::SealedDry));
        w.player_mut().pos = TRAIL;
        w.camp.trailhead = Some(TRAIL);
        let r = w.new_rival().unwrap();
        w.rivals[r].members = 3;
        w.refresh_sight();
        (w, stone, tomb)
    }

    fn set_out(w: &mut World, r: usize) -> usize {
        let mut events = Vec::new();
        assert!(w.start_procession(r, &mut events));
        let g = w.crews.march.0.unwrap().gang;
        assert_eq!(w.marching_rival(), Some(r));
        assert_eq!(w.gangs[g].name, w.rivals[r].name);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(s) if s.contains(&w.rivals[r].leader))));
        assert!(!w.start_procession(r, &mut events));
        w.gangs[g].standing = Standing::Friends;
        g
    }

    #[test]
    fn camp_road_truce_allows_passage_but_a_betrayal_survives_the_return() {
        use crate::faction::Approach;
        let (mut w, _, tomb) = pitch();
        let mut events = Vec::new();
        assert!(w.start_procession(0, &mut events));
        let g = w.crews.march.0.unwrap().gang;
        let id = w.gangs[g].leader;
        assert_eq!(w.standing(g), Standing::Truce);
        assert!(w.hail(id, &mut events));
        let offers = w.parley_offers();
        assert!(!offers.iter().any(|o| o.approach == Approach::Pay));
        assert!(offers
            .iter()
            .any(|o| o.approach == Approach::Compact(g, tomb)));
        let coins = w.purse();
        w.player_parley(Approach::Leave, &mut events);
        assert_eq!(w.purse(), coins);
        assert_eq!(w.standing(g), Standing::Truce);
        w.gang_struck(id, &mut events);
        assert_eq!(w.standing(g), Standing::Foes);
        w.finish_procession(&mut events);
        // Even a better reputation elsewhere cannot erase a personal grudge.
        w.repute = 3;
        assert!(w.start_procession(0, &mut events));
        let second = w.crews.march.0.unwrap().gang;
        assert_eq!(w.standing(second), Standing::Unmet);
        assert!(w.crew_regard(second) < 0);
    }

    #[test]
    fn a_rescued_leader_sets_out_as_a_friend() {
        let (mut w, _, _) = pitch();
        let mut events = Vec::new();
        assert!(w.start_procession(0, &mut events));
        let g = w.crews.march.0.unwrap().gang;
        w.crew_rescued(g, w.gangs[g].leader, &mut events);
        w.finish_procession(&mut events);
        assert!(w.start_procession(0, &mut events));
        let next = w.crews.march.0.unwrap().gang;
        assert_eq!(w.standing(next), Standing::Friends);
    }

    #[test]
    fn a_physical_round_trip_survives_reload_and_pays_once() {
        let (mut w, stone, tomb) = pitch();
        let g = set_out(&mut w, 0);
        let members = w.gang_alive(g);
        let mut events = Vec::new();
        for _ in 0..180 {
            w.pass_time(cost::WAIT, &mut events);
            if w.crews.march.0.unwrap().phase == Phase::Below && w.gangs[g].work > 0 {
                break;
            }
        }
        assert!(w.structure(stone).gone);
        assert!(w.gangs[g].work > 0 && w.gangs[g].work < WORK_TURNS);
        assert!(w.actor(w.gangs[g].leader).pos.is_adjacent(LID));
        assert!(members.iter().all(|&id| w.actor(id).pos.level == CRYPTS));
        assert!(events.iter().any(|e| matches!(e,Event::ActorMoved{to,..} if to.level == SURFACE && to.x == 11 && to.y >= 10)));
        let seed = (0..1000)
            .find(|&seed| {
                w.play_rng = crate::rng::Rng::new(seed);
                w.raid_outcome() == raids::Outcome::Partial
            })
            .unwrap();
        w.play_rng = crate::rng::Rng::new(seed);
        let bytes = postcard::to_allocvec(&w).unwrap();
        let mut restored: World = postcard::from_bytes(&bytes).unwrap();
        let mut replay = Vec::new();
        let before = events.len();
        w.pass_time(200 * cost::WAIT, &mut events);
        restored.pass_time(200 * cost::WAIT, &mut replay);
        assert_eq!(&events[before..], replay);
        assert_eq!(w.crews.march, restored.crews.march);
        assert_eq!(w.crews.march.0.unwrap().phase, Phase::Home);
        assert_eq!(w.procession_headcount(), 0);
        for id in members {
            let mut crossings = Vec::new();
            for e in &events {
                if let Event::ActorMoved { actor, from, to } = e {
                    if *actor != id {
                        continue;
                    }
                    assert_ne!(*to, MOUTH);
                    assert_ne!(*to, foot(MOUTH));
                    if from.level == to.level {
                        assert!(from.is_adjacent(*to));
                    } else {
                        let (top, bottom) = if from.level == SURFACE {
                            (from, to)
                        } else {
                            (to, from)
                        };
                        assert!(top.is_adjacent(MOUTH) && bottom.is_adjacent(foot(MOUTH)));
                        crossings.push(to.level);
                    }
                }
            }
            assert_eq!(crossings, [CRYPTS, SURFACE]);
            assert!(w.actor(id).pos.is_adjacent(TRAIL));
        }
        assert!(w.structure(tomb).burial.is_none());
        let haul = w.gangs[g].haul;
        assert!(haul > 0);
        assert_eq!(w.completed_rival_digs(), 1);
        w.rivals_turn(&[], &[], &mut events);
        assert_eq!(w.finish_procession(&mut events), None);
        assert_eq!(w.rivals[0].haul, haul);
        assert_eq!(w.rivals[0].members, 3);
        assert!(!w.rivals[0].lost);
        assert_eq!(w.completed_rival_digs(), 1);
    }

    #[test]
    fn a_missing_stair_or_hidden_lid_never_draws_a_party() {
        let (mut w, _, tomb) = pitch();
        w.levels[CRYPTS].set_tile(MOUTH.x, MOUTH.y, Tile::EarthFloor);
        assert!(!w.start_procession(0, &mut Vec::new()));
        w.levels[CRYPTS].set_tile(MOUTH.x, MOUTH.y, Tile::StairsUp);
        w.structures[tomb.0 as usize].hidden = true;
        assert!(!w.start_procession(0, &mut Vec::new()));
        w.structures[tomb.0 as usize].hidden = false;
        w.levels[CRYPTS].set_tile(24, 5, Tile::Pillar);
        let door = w.door_to_open(GridPos::new(CRYPTS, 24, 5)).unwrap();
        w.structures[door.0 as usize].locked = true;
        assert!(!w.start_procession(0, &mut Vec::new()));
        assert!(w.gangs.is_empty());
    }

    #[test]
    fn a_blocked_stair_keeps_the_crew_above_ground() {
        let (mut w, stone, tomb) = pitch();
        let g = set_out(&mut w, 0);
        w.player_mut().pos = foot(MOUTH);
        let mut events = Vec::new();
        w.pass_time(300 * cost::WAIT, &mut events);
        assert!(w.structure(stone).gone);
        assert!(w.structure(tomb).burial.is_some());
        assert_eq!(w.completed_rival_digs(), 0);
        assert_eq!(w.crews.march.0.unwrap().phase, Phase::Home);
        assert!(!events.iter().any(|e| matches!(e,Event::ActorMoved{actor,to,..} if w.gangs[g].members.contains(actor) && to.level == CRYPTS)));
    }

    #[test]
    fn calling_off_a_claim_preserves_work_but_gives_up_the_prize() {
        let (mut w, stone, tomb) = pitch();
        let g = set_out(&mut w, 0);
        for _ in 0..120 {
            w.pass_time(cost::WAIT, &mut Vec::new());
            if w.structure(stone).work_done > 0 {
                break;
            }
        }
        let done = w.structure(stone).work_done;
        assert!(done > 0 && done < w.structure(stone).work_total);
        assert!(!w.recall_procession(g + 1));
        assert!(w.recall_procession(g));
        assert_eq!(w.gangs[g].goal, None);
        w.pass_time(140 * cost::WAIT, &mut Vec::new());
        assert_eq!(w.crews.march.0.unwrap().phase, Phase::Home);
        assert_eq!(w.structure(stone).work_done, done);
        assert!(!w.structure(stone).gone && w.structure(tomb).burial.is_some());
        assert_eq!(w.completed_rival_digs(), 0);
    }

    #[test]
    fn the_leader_waits_for_stragglers_and_can_end_their_parley() {
        let (mut w, _, _) = pitch();
        let g = set_out(&mut w, 0);
        assert!(w.recall_procession(g));
        let members = w.gang_alive(g);
        let leader = w.gangs[g].leader;
        w.actor_mut(leader).pos = TRAIL.offset(1, 0);
        w.actor_mut(members[1]).pos = TRAIL.offset(0, 1);
        w.actor_mut(members[2]).pos = TRAIL.offset(4, 1);
        let mut events = Vec::new();
        w.procession_step(g, leader, &mut events).unwrap();
        assert!(w.actor(leader).alive);
        w.gangs[g].standing = Standing::Unmet;
        w.set_gang_mood(g, crate::faction::Mood::Wary);
        assert!(w.hail(members[1], &mut events));
        assert_eq!(w.standing(g), Standing::Parley);
        w.player_mut().pos = foot(MOUTH);
        w.pass_time((crate::faction::PATIENCE + 24) * cost::WAIT, &mut events);
        assert_eq!(w.talking, None);
        assert_eq!(w.crews.march.0.unwrap().phase, Phase::Home);
        assert_eq!(w.crews.march.0.unwrap().escaped, 3);
    }

    #[test]
    fn a_routed_party_counts_survivors_and_cannot_take_a_second_dig() {
        let (mut w, stone, tomb) = pitch();
        let g = set_out(&mut w, 0);
        w.player_mut().pos = foot(MOUTH);
        w.send_off(g);
        let mut events = Vec::new();
        w.pass_time(8 * cost::WAIT, &mut events);
        assert_eq!(w.procession_headcount(), 0);
        assert_eq!(w.crews.march.0.unwrap().escaped, 3);
        w.rivals_turn(&[], &[], &mut events);
        assert_eq!(w.rivals[0].members, 3);
        assert!(!w.rivals[0].lost);
        assert!(!w.structure(stone).gone && w.structure(tomb).burial.is_some());
        assert_eq!(w.completed_rival_digs(), 0);
    }

    #[test]
    fn a_first_field_crew_can_follow_the_actual_terrain_both_ways() {
        let b = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
        assert_eq!(w.region().unwrap().here, 0);
        assert!(w.districts.is_empty());
        let r = w.new_rival().unwrap();
        let g = set_out(&mut w, r);
        let other_walkers = (0x0200_1000..=0x0200_1fff)
            .filter(|&route| {
                crate::wanderers::first_field_member(route).is_some() && !w.walking_with_crew(route)
            })
            .count();
        assert_eq!(
            other_walkers + w.procession_headcount(),
            crate::burglars::STARTER_NAMES.len()
        );
        let trip = w.crews.march.0.unwrap();
        let mouth = w.mounds[trip.mound].0;
        let goal = w.structure(w.gangs[g].goal.unwrap()).pos;
        let trail = w.trailhead().unwrap();
        assert_eq!(goal.level, CRYPTS);
        assert_eq!(w.zone_at(goal), w.zone_at(mouth));
        assert!(w.gang_alive(g).iter().all(|&id| {
            let p = w.actor(id).pos;
            p != trail && p.distance(trail) <= RULES.muster as u32 + 1
        }));
        // Advance only this party to isolate the generated route from
        // combat, parley and other diggers. The fixture above uses the
        // full scheduler to check timing, interruptions and persistence.
        let mut events = Vec::new();
        for _ in 0..800 {
            for id in w.gang_alive(g) {
                w.procession_step(g, id, &mut events).unwrap();
            }
            if w.procession_headcount() == 0 {
                break;
            }
        }
        let trip = w.crews.march.0.unwrap();
        assert!(trip.attempted, "{trip:?}, {mouth:?}, {goal:?}");
        assert_eq!(trip.phase, Phase::Home);
        assert!(w.gangs[g]
            .members
            .iter()
            .all(|&id| w.actor(id).pos.is_adjacent(trail)));
    }
}
