//! The burglars of the camp who are out on a burial field by themselves.
//! Some only pass. Some dig trial pits in the open ground between the
//! mounds, some work in pairs at the shut door of one, and some go in where
//! a mound stands open and come out with what they found, or in a hurry.
//!
//! Like the people of the camp they are not actors. Where one is follows
//! from the ground, the day and the clock, and who does what from the state
//! of the mound, so nothing of it is saved. What they change is real,
//! though: a door they dig at gives way in the end, and a burial they have
//! had their hands in is not whole any more. [`Wanderers`] keeps what cannot
//! be read off the field, and only until the looter's next visit.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};

use serde::{Deserialize, Serialize};

use crate::actor::ActorId;
use crate::burglars::{Offer, Partner};
use crate::camp::silver;
use crate::camp_walkers::{class_of, Activity, CampWalker};
use crate::check::Difficulty;
use crate::dialogue::Reply;
use crate::entity::{StructureId, StructureKind};
use crate::field::{CRYPTS, SURFACE};
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::ground::roll;
use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::tile::Tile;
use crate::world::{Event, World};

const DAY: u64 = DAY_TURNS + NIGHT_TURNS;
/// Added to the number of a lane for the second of a pair.
const MATE: usize = 0x800;
/// The lanes of a field are told apart by these bits of a route.
const LANE: usize = 0xfff;
/// Nobody whose mound is farther off than this can be in sight.
const NEAR: u32 = 64;
/// How far somebody goes in under a mound.
const DEEP: usize = 14;
/// Turns a sack of earth is stood with at either end.
const HEAVE: usize = 3;

// Streams of `ground::roll`.
const TRADE: u64 = 90;
const PICK: u64 = 91;
const LATE: u64 = 92;
const BEGUN: u64 = 93;
const PIT: u64 = 94;
const LINE: u64 = 95;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanderers {
    visit: u32,
    /// Who has been got to leave a cairn, by lane, and when.
    aside: BTreeMap<usize, u64>,
    /// Who was told to go and did not.
    stood: BTreeSet<usize>,
    /// The mounds a pair has opened, and when.
    opened: BTreeMap<usize, u64>,
    /// What each lane has had out of a burial, in tenths of silver.
    took: BTreeMap<usize, u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Round {
    all: u64,
    ready: u64,
    below: u64,
    fright: u64,
    sort: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    every: usize,
    first_limit: usize,
    lead_after: usize,
    lead_paces: u32,
    trail: Vec<(i32, i32)>,
    barrow: Vec<(i32, i32)>,
    hours: (u64, u64),
    explore: u32,
    dig: u32,
    pits: u64,
    probe: u64,
    reach: i32,
    openers: usize,
    pace: (u64, u64),
    begun: (u32, u32),
    round: Round,
    finds: usize,
    fire_light: i32,
    torch: i32,
    claim: (u32, u32, u32),
    stare: (Difficulty, Difficulty),
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/field_walkers.ron",
        include_str!("../../../data/field_walkers.ron"),
        |source| {
            let r: Rules = ron::from_str(source).map_err(|e| format!("field_walkers.ron: {e}"))?;
            // Leave room to use the post or entrance without hailing a walker.
            let lanes = [&r.trail, &r.barrow].into_iter().all(|lane| {
                lane.len() > 1
                    && lane[0].1.abs() >= 3
                    && lane.windows(2).all(|s| s[1] == (s[0].0 + 1, s[0].1))
            });
            let n = &r.round;
            let day = r.hours.0 < r.hours.1 && r.hours.1 < DAY_TURNS;
            let round = n.fright < n.below && n.ready + n.below + n.sort + 60 < n.all;
            if !lanes
                || !day
                || !round
                || r.every == 0
                || r.first_limit > crate::burglars::STARTER_NAMES.len()
                || r.first_limit < 3
                || r.lead_after == 0
                || r.lead_paces == 0
                || r.openers > (r.first_limit - 3) / 2
                || r.pits == 0
                || r.probe == 0
                || r.probe >= (r.hours.1 - r.hours.0) / r.pits
                || r.pace.0.min(r.pace.1) == 0
            {
                return Err("field_walkers.ron: check the lanes, hours and rounds".into());
            }
            Ok(r)
        },
    )
});

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Work {
    caption: String,
    greet: Vec<String>,
    ask: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DigWords {
    friend: String,
    stranger: String,
    nothing: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InsideWords {
    one: String,
    many: String,
    quiet: String,
    robbed: String,
    dead: String,
    took: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaimWords {
    ask: String,
    terms: String,
    pay: String,
    stare: String,
    paid: String,
    left: String,
    stood: String,
    gone: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Looks {
    pit: String,
    old: String,
    heap: String,
    fire: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeeperWords {
    ask: String,
    near: String,
    probe: String,
    word: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    deeper: DeeperWords,
    work: HashMap<Activity, Work>,
    dig: DigWords,
    open: String,
    shut: String,
    inside: InsideWords,
    and: String,
    camp: Vec<String>,
    claim: ClaimWords,
    opened: String,
    broken: String,
    pit: String,
    looks: Looks,
    /// Under the name of somebody at work, in a talk.
    out: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/wanderers.ron",
        include_str!("../../../data/text/wanderers.ron"),
        |s| ron::from_str(s).map_err(|e| format!("data/text/wanderers.ron: {e}")),
    )
});

/// What somebody with a mound of their own is there for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trade {
    Pass,
    Dig,
    /// The first of a pair at a shut door, and the one who carries.
    Open,
    Carry,
    Explore,
    /// Stays at the door while the other explores.
    Mind,
}

/// What they have done to the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    /// A pit, from the first cut to waist deep: 0 to 3.
    Pit(u8),
    /// One of the day before.
    Old,
    /// What came out of an entrance: 0 to 2.
    Heap(u8),
    Fire,
}

/// Goes somewhere, and does something there until the next.
#[derive(Debug, Clone)]
struct Leg {
    at: u64,
    way: Vec<GridPos>,
    does: Activity,
    /// What they face at the end of it.
    face: GridPos,
    /// There and back again with a sack, for as long as it lasts.
    hauls: bool,
    /// Under the mound, for so many turns.
    inside: u64,
}

struct Pit {
    at: GridPos,
    from: u64,
    until: u64,
}

struct Plan {
    legs: Vec<Leg>,
    pits: Vec<Pit>,
    fire: Option<GridPos>,
    heap: Option<GridPos>,
}

struct Place {
    pos: GridPos,
    does: Activity,
    facing_right: bool,
    /// How long they have been under the mound, and for how long in all.
    inside: Option<(u64, u64)>,
}

impl Plan {
    fn at(&self, t: u64) -> Place {
        let leg = self
            .legs
            .iter()
            .rev()
            .find(|l| l.at <= t)
            .unwrap_or(&self.legs[0]);
        let gone = (t - leg.at.min(t)) as usize;
        let last = leg.way.len() - 1;
        let step = |n: usize, m: usize, does| Place {
            pos: leg.way[n],
            does,
            facing_right: match leg.way[m].x - leg.way[n].x {
                0 => leg.face.x >= leg.way[n].x,
                dx => dx > 0,
            },
            inside: None,
        };
        if leg.hauls {
            let lap = 2 * (last + HEAVE);
            let n = gone % lap;
            return if n < last + HEAVE {
                step(n.min(last), (n + 1).min(last), Activity::Carry)
            } else {
                let n = (n - last - HEAVE).min(last);
                step(last - n, last - (n + 1).min(last), Activity::Carry)
            };
        }
        if gone < last {
            return step(gone, gone + 1, Activity::Walking);
        }
        Place {
            pos: leg.way[last],
            does: leg.does,
            facing_right: leg.face.x >= leg.way[last].x,
            inside: (leg.inside > 0).then(|| ((gone - last) as u64, leg.inside)),
        }
    }
}

type Key = (u64, usize, usize, bool, u64, Trade, bool, u64);

static PLANS: LazyLock<Mutex<HashMap<Key, Arc<Plan>>>> = LazyLock::new(Default::default);

/// One mound with somebody at it.
#[derive(Clone, Copy)]
struct Lane {
    /// Its number, and that of the route.
    n: usize,
    mound: usize,
    mouth: GridPos,
}

/// Slot in the named company, independent of how often the looter visits.
/// The trail is zero, then one per mound, then the partners of the openers.
pub(crate) fn first_field_member(route: usize) -> Option<usize> {
    if (route >> 12) & LANE != 1 {
        return None;
    }
    let n = route & LANE;
    let last = RULES.first_limit - 1 - RULES.openers;
    if n <= last {
        Some(n)
    } else if (MATE + 1..=MATE + RULES.openers).contains(&n) {
        Some(last + (n - MATE))
    } else {
        None
    }
}

impl World {
    // ---- who is where ----------------------------------------------------

    /// Whether other burglars of the camp come to the ground in hand:
    /// generated fields only, and no lone cairn, which no crew knows of.
    fn has_wanderers(&self) -> bool {
        !self.at_camp()
            && self.abroad().is_none()
            && self.mound_info(0).is_some()
            && self.in_the_wild().is_none()
    }

    pub(crate) fn starter_field(&self) -> bool {
        self.region().is_some_and(|r| r.here == 0) && self.has_wanderers()
    }

    /// Reserve the same work sites even when the party goes below, a door
    /// gives way or a new day starts. Picking by sight or by the live seals
    /// would send a replacement every time somebody left their post.
    fn first_mounds(&self) -> Vec<usize> {
        let mounds = self.mounds();
        let post = self.camp.trailhead.unwrap_or(mounds[0].0);
        let count = RULES.first_limit - 1 - RULES.openers;
        let mut sites: Vec<usize> = Vec::with_capacity(count);
        let mut choices: Vec<usize> = (0..mounds.len()).step_by(RULES.every).collect();
        for i in 0..count.min(choices.len()) {
            let score = |&&m: &&usize| {
                let (p, state) = mounds[m];
                let suitable = if i < RULES.openers {
                    matches!(state, MoundState::Sealed | MoundState::Buried)
                        && !self.keeper_sealed(m)
                } else if i == RULES.openers {
                    matches!(state, MoundState::Open | MoundState::Plundered)
                        && !self.keeper_sealed(m)
                } else {
                    true
                };
                // One pair near the trail, one traveller on the far edge,
                // and room between the other claims and trial pits.
                let spread = if i == 0 {
                    u32::MAX - p.distance(post)
                } else if i + 1 == count {
                    p.distance(post)
                } else {
                    sites
                        .iter()
                        .map(|&s| p.distance(mounds[s].0))
                        .min()
                        .unwrap()
                };
                (suitable, spread)
            };
            let m = *choices.iter().max_by_key(score).unwrap();
            sites.push(m);
            choices.retain(|&other| other != m);
        }
        sites
    }

    fn lanes(&self) -> impl Iterator<Item = Lane> + '_ {
        let sites = self.starter_field().then(|| self.first_mounds());
        let count = sites
            .as_ref()
            .map_or_else(|| self.mounds().len().div_ceil(RULES.every), Vec::len);
        (0..count).map(move |i| {
            let mound = sites.as_ref().map_or(i * RULES.every, |s| s[i]);
            Lane {
                n: i + 1,
                mound,
                mouth: self.mounds()[mound].0,
            }
        })
    }

    /// The visit, the field and the lane. The circuits of the camp have
    /// small numbers, so a route says where it belongs.
    fn route_of(&self, lane: usize) -> usize {
        let field = self.region().map_or(0, |r| r.here) as u64;
        ((u64::from(self.camp.visit) << 24) | ((field + 1) << 12) | lane as u64) as usize
    }

    /// Everything about a field that never changes, in one number.
    fn ground_seed(&self) -> u64 {
        let seed = self.region().map_or(0, |r| r.seed);
        let field = self.region().map_or(0, |r| r.here) as u64;
        self.mounds()
            .iter()
            .fold(seed ^ (field << 40), |n, (p, _)| {
                n.rotate_left(7).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ ((p.x as u64) << 20)
                    ^ p.y as u64
            })
    }

    /// What shuts a mound, if anything still does.
    fn seal_of(&self, mound: usize) -> Option<StructureId> {
        let mouth = self.mounds[mound].0;
        let cell = self.levels[mouth.level].cell(mouth.x, mouth.y)?;
        cell.structures.iter().copied().find(|s| {
            let st = self.structure(*s);
            !st.gone
                && matches!(
                    st.kind,
                    StructureKind::Capstone | StructureKind::BuriedEntrance
                )
        })
    }

    /// The mounds a pair is at today. One the looter has opened, or they
    /// have, still counts: it is their pitch.
    fn pitches(&self, ground: u64) -> Vec<usize> {
        let day = (self.turn() / DAY) as i32;
        let first = self.starter_field();
        let mut out: Vec<(u32, usize)> = self
            .lanes()
            .filter(|l| !first || l.n <= RULES.openers)
            .filter(|l| {
                matches!(
                    self.mounds[l.mound].1,
                    MoundState::Sealed | MoundState::Buried
                )
            })
            .filter(|l| !self.keeper_sealed(l.mound))
            .map(|l| (roll(ground, PICK, l.n as i32, day), l.n))
            .collect();
        out.sort_unstable();
        out.truncate(RULES.openers);
        out.into_iter().map(|(_, n)| n).collect()
    }

    fn trade_of(&self, lane: Lane, ground: u64, pitches: &[usize], day: u64) -> Trade {
        let shut = self.seal_of(lane.mound).is_some();
        if pitches.contains(&lane.n) && !self.gave_way(lane.n) {
            return if shut { Trade::Open } else { Trade::Explore };
        }
        let hand = |salt| roll(ground, salt, lane.n as i32, day as i32) % 100;
        let open = !shut
            && self.mounds[lane.mound].1 != MoundState::Collapsed
            && !self.keeper_sealed(lane.mound);
        let first = self.starter_field();
        if first && lane.n == RULES.openers + 2 {
            Trade::Dig
        } else if open
            && !self.gave_way(lane.n)
            && (first && lane.n == RULES.openers + 1 || hand(TRADE) < RULES.explore)
        {
            Trade::Explore
        } else if self.gave_way(lane.n) || hand(LATE) < RULES.dig {
            Trade::Dig
        } else {
            Trade::Pass
        }
    }

    fn gave_way(&self, lane: usize) -> bool {
        self.wanderers.visit == self.camp.visit && self.wanderers.aside.contains_key(&lane)
    }

    /// The living dead and the vermin under a mound, by name. Those who
    /// came with the looter or with a gang do not count.
    fn stirs_below(&self, mound: usize) -> Vec<&'static str> {
        let zone = mound as u16 + 1;
        let mut names = Vec::new();
        for (id, a) in self.actors() {
            if a.alive
                && id != ActorId::PLAYER
                && a.pos.level == CRYPTS
                && self.zone_at(a.pos) == zone
                && self.gang_of(id).is_none()
                && self.hand_of(id).is_none()
                && !names.contains(&self.actor_name(id))
            {
                names.push(self.actor_name(id));
            }
        }
        names
    }

    fn plan(&self, lane: Lane, trade: Trade, ground: u64, day: u64) -> Arc<Plan> {
        let fright = trade == Trade::Explore && !self.stirs_below(lane.mound).is_empty();
        // Whoever has just got a door open starts from there.
        let since = match self.wanderers.opened.get(&lane.mound) {
            Some(&at) if at / DAY == day => turn_of_day(at),
            _ => 0,
        };
        let key = (
            ground,
            lane.n,
            lane.mound,
            self.starter_field(),
            day,
            trade,
            fright,
            since,
        );
        if let Some(plan) = PLANS.lock().expect("no plan panics").get(&key) {
            return plan.clone();
        }
        let plan = Arc::new(self.make_plan(lane, trade, ground, day, fright, since));
        let mut plans = PLANS.lock().expect("no plan panics");
        if plans.len() > 4000 {
            plans.clear();
        }
        plans.insert(key, plan.clone());
        plan
    }

    /// Open ground with nothing standing on it.
    fn bare_ground(&self, p: GridPos) -> bool {
        self.levels[SURFACE].cell(p.x, p.y).is_some_and(|c| {
            matches!(c.tile, Tile::Grass { .. } | Tile::Path) && c.structures.is_empty()
        })
    }

    /// The way from one place to another over bare ground, both ends in it.
    /// `last` is taken as it is: it may be the mouth of a mound.
    fn way_over(&self, from: GridPos, to: GridPos) -> Option<Vec<GridPos>> {
        const ROUND: i32 = 12;
        let (x0, x1) = (from.x.min(to.x) - ROUND, from.x.max(to.x) + ROUND);
        let (y0, y1) = (from.y.min(to.y) - ROUND, from.y.max(to.y) + ROUND);
        let ok = |p: GridPos| {
            (x0..=x1).contains(&p.x) && (y0..=y1).contains(&p.y) && (p == to || self.bare_ground(p))
        };
        walk(from, &ok, |p, _| p == to)
    }

    fn make_plan(
        &self,
        lane: Lane,
        trade: Trade,
        ground: u64,
        day: u64,
        fright: bool,
        since: u64,
    ) -> Plan {
        let mouth = lane.mouth;
        let near = |(x, y): (i32, i32)| mouth.offset(x, y);
        let first = |places: &[(i32, i32)], but: &[GridPos]| {
            places
                .iter()
                .map(|p| near(*p))
                .find(|p| self.bare_ground(*p) && !but.contains(p))
        };
        // The fire is off to a side, where it does not light the door.
        let fire = [4, -4, 5, -5, 3, -3]
            .into_iter()
            .flat_map(|x| [3, 4, 2, 5].map(|y| near((x, y))))
            .find(|f| {
                [-1, 0, 1]
                    .iter()
                    .all(|dx| self.bare_ground(f.offset(*dx, 0)))
            });
        let mate = matches!(trade, Trade::Carry | Trade::Mind);
        let side = if mate { -1 } else { 1 };
        let fallback = first(&[(1, 2), (-1, 2), (0, 2), (0, 1)], &[]).unwrap_or(near((0, 1)));
        let seat = fire.map_or(fallback, |f| f.offset(-side, 0));
        let post = first(
            &[(side, 1), (2 * side, 1), (side, 2), (2 * side, 2)],
            &[seat],
        )
        .unwrap_or(fallback);
        let heap = [(-4, 2), (4, 1), (-5, 1), (-3, 3), (5, 2)]
            .into_iter()
            .map(near)
            .find(|p| self.bare_ground(*p) && fire.is_none_or(|f| f.distance(*p) > 1));
        let (start, end) = RULES.hours;
        let late = u64::from(roll(ground, LATE, -(lane.n as i32), day as i32) % 60);
        let mut legs = vec![Leg {
            at: 0,
            way: vec![seat],
            does: Activity::Camp,
            face: fire.unwrap_or(mouth),
            hauls: false,
            inside: 0,
        }];
        let mut pits = Vec::new();
        let go = |legs: &mut Vec<Leg>, at: u64, to: GridPos, does, face| {
            let from = *legs.last().unwrap().way.last().unwrap();
            legs.push(Leg {
                at,
                way: self.way_over(from, to).unwrap_or_else(|| vec![to]),
                does,
                face,
                hauls: false,
                inside: 0,
            });
        };
        match trade {
            Trade::Pass => {}
            Trade::Open => go(&mut legs, start + late, post, Activity::Unearth, mouth),
            // One who was there when the door gave way is at it already.
            Trade::Mind if since > 0 => legs.push(Leg {
                way: vec![post],
                does: Activity::Mind,
                face: mouth,
                ..legs[0].clone()
            }),
            Trade::Mind => go(&mut legs, start + late, post, Activity::Mind, mouth),
            Trade::Carry => {
                go(&mut legs, start + late, post, Activity::Carry, mouth);
                if let Some(way) = heap.and_then(|h| self.way_over(post, h)) {
                    let at = start + late + legs[1].way.len() as u64;
                    // The last sack is seen off before they stop.
                    let lap = 2 * (way.len() - 1 + HEAVE) as u64;
                    let done = Leg {
                        at: at + end.saturating_sub(at) / lap * lap,
                        way: vec![post],
                        ..legs[1].clone()
                    };
                    legs.push(Leg {
                        at,
                        way,
                        hauls: true,
                        ..legs[1].clone()
                    });
                    legs.push(done);
                }
            }
            Trade::Dig => {
                let sites = self.pit_sites(lane, ground, day, seat);
                let each = (end - start) / RULES.pits;
                let probe = if self.starter_field() { RULES.probe } else { 0 };
                let mut at = start + late;
                for (k, &(pit, stand)) in sites.iter().enumerate() {
                    go(&mut legs, at, stand, Activity::Dig, pit);
                    let until = start + each * (k as u64 + 1);
                    let leg = legs.last_mut().unwrap();
                    let arrived = at + leg.way.len() as u64 - 1;
                    // They test the exact patch they will dig. Leave time to break
                    // ground even when the walk to the new site takes a detour.
                    if arrived + 1 >= until {
                        legs.pop();
                        break;
                    }
                    let dig = arrived + probe.min(until - arrived - 2);
                    if dig > arrived {
                        leg.does = Activity::Probe;
                        go(&mut legs, dig, stand, Activity::Dig, pit);
                    }
                    pits.push(Pit {
                        at: pit,
                        from: dig + 1,
                        until,
                    });
                    at = until;
                }
            }
            Trade::Explore => {
                let r = &RULES.round;
                let mut at = if since > 0 { since + 1 } else { start + late };
                if since > 0 {
                    legs.push(Leg {
                        way: vec![post],
                        does: Activity::Ready,
                        face: mouth,
                        ..legs[0].clone()
                    });
                }
                let lane_of = |dx| {
                    let row = RULES.barrow.iter().map(|p| near(*p));
                    let mut row: Vec<GridPos> = row.filter(|p| self.bare_ground(*p)).collect();
                    row.sort_by_key(|p| (p.x - mouth.x) * dx);
                    row.first().copied().unwrap_or(fallback)
                };
                while at + r.all < end {
                    let below = if fright { r.fright } else { r.below };
                    go(&mut legs, at, post, Activity::Ready, mouth);
                    go(&mut legs, at + r.ready, mouth, Activity::Search, mouth);
                    let down = legs.last_mut().unwrap();
                    down.inside = below;
                    let out = at + r.ready + down.way.len() as u64 - 1 + below;
                    if fright {
                        go(&mut legs, out, lane_of(-side), Activity::Wary, mouth);
                    } else {
                        go(&mut legs, out, seat, Activity::Sort, fire.unwrap_or(mouth));
                        let (a, b) = (lane_of(1), lane_of(-1));
                        go(&mut legs, out + r.sort, a, Activity::Walking, mouth);
                        go(&mut legs, out + r.sort + 30, b, Activity::Walking, mouth);
                    }
                    at += r.all;
                }
            }
        }
        go(&mut legs, end, seat, Activity::Camp, fire.unwrap_or(mouth));
        Plan {
            legs,
            pits,
            fire: fire.filter(|_| trade != Trade::Pass),
            heap: heap.filter(|_| matches!(trade, Trade::Open | Trade::Explore)),
        }
    }

    /// Where a digger opens the ground today, each with a place to stand:
    /// on the lines from this mound to those about it, where a grave would
    /// lie that somebody wanted near the others and not seen.
    fn pit_sites(
        &self,
        lane: Lane,
        ground: u64,
        day: u64,
        from: GridPos,
    ) -> Vec<(GridPos, GridPos)> {
        let mut others: Vec<GridPos> = self
            .mounds()
            .iter()
            .map(|m| m.0)
            .filter(|p| *p != lane.mouth && p.distance(lane.mouth) < 60)
            .collect();
        others.sort_by_key(|p| (p.distance(lane.mouth), p.x, p.y));
        others.truncate(4);
        let salt = lane.n as i32 * 64;
        let mut out: Vec<(GridPos, GridPos)> = Vec::new();
        for n in 0..90 {
            if out.len() as u64 >= RULES.pits || others.is_empty() {
                break;
            }
            let r = |k: i32| roll(ground, PIT, salt + k, day as i32 * 100 + n) as i32 & 0xffff;
            let to = others[n as usize % others.len()];
            let share = 30 + r(0) % 45;
            let at = lane.mouth.offset(
                (to.x - lane.mouth.x) * share / 100 + r(1) % 9 - 4,
                (to.y - lane.mouth.y) * share / 100 + r(2) % 9 - 4,
            );
            let stand = at.offset(-1, 0);
            let level = &self.levels[SURFACE];
            let open = (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    let p = at.offset(dx, dy);
                    self.bare_ground(p) && self.zone_at(p) == 0
                })
            });
            if open
                && matches!(level.tile(at.x, at.y), Tile::Grass { .. })
                && at.distance(lane.mouth) as i32 <= RULES.reach
                && at.distance(lane.mouth) > 5
                && out.iter().all(|(p, _)| p.distance(at) > 3)
                && !self.engines.unmarked.iter().any(|u| u.at.distance(at) < 3)
                && self
                    .way_over(out.last().map_or(from, |o| o.1), stand)
                    .is_some_and(|w| w.len() < 80)
            {
                out.push((at, stand));
            }
        }
        out
    }

    // ---- the crowd -------------------------------------------------------

    /// Everybody of them the looter can see.
    pub(crate) fn wanderers_in_sight(&self) -> Vec<CampWalker> {
        let mut crowd = Vec::new();
        if !self.has_wanderers() {
            return crowd;
        }
        match self.player().pos.level {
            SURFACE => {
                self.trail_walker(&mut crowd);
                let ground = self.ground_seed();
                let pitches = self.pitches(ground);
                let here = self.player().pos;
                for lane in self.lanes().filter(|l| l.mouth.distance(here) < NEAR) {
                    self.lane_crowd(lane, ground, &pitches, &mut crowd);
                }
            }
            CRYPTS => {
                if let Some((route, place)) = self.one_below() {
                    self.stand_there(route, place, 1, &mut crowd);
                }
            }
            _ => {}
        }
        crowd
    }

    fn trail_walker(&self, crowd: &mut Vec<CampWalker>) {
        if let Some(post) = self.camp.trailhead {
            self.passer(0, post, &RULES.trail, crowd);
        }
    }

    /// Somebody on their way past, up and down a clear row.
    fn passer(&self, n: usize, anchor: GridPos, lane: &[(i32, i32)], crowd: &mut Vec<CampWalker>) {
        let at = |&(x, y): &(i32, i32)| anchor.offset(x, y);
        let route = self.route_of(n);
        if self.walker_recruited(route) || !lane.iter().any(|o| self.is_visible(at(o))) {
            return;
        }
        let Some(clear) = lane
            .split(|o| !self.bare_ground(at(o)))
            .filter(|s| s.len() > 1)
            .max_by_key(|s| s.len())
        else {
            return;
        };
        let end = clear.len() - 1;
        let phase = (self.turn() as usize + end / 2 + n) % (2 * end);
        let x = phase.min(2 * end - phase);
        let place = Place {
            pos: at(&clear[x]),
            does: Activity::Walking,
            facing_right: phase > 0 && phase <= end,
            inside: None,
        };
        // Step round the looter on the side away from the entrance.
        self.stand_there(route, place, clear[x].1.signum(), crowd);
    }

    /// Puts somebody where they mean to be, or a step from it if that is
    /// taken. Nobody is drawn on top of the looter, a creature or goods.
    fn stand_there(&self, route: usize, place: Place, away: i32, crowd: &mut Vec<CampWalker>) {
        if !self.is_visible(place.pos) {
            return;
        }
        let ghost = self.whisperer_in_view();
        let level = self.current_level();
        let free = |p: GridPos| {
            self.is_visible(p)
                && Some(p) != ghost
                && !crowd.iter().any(|w| w.pos == p)
                && level.cell(p.x, p.y).is_some_and(|c| {
                    !c.has_entities()
                        && (p.level != SURFACE || matches!(c.tile, Tile::Grass { .. } | Tile::Path))
                })
                && self.is_passable(p)
                && self.actor_at(p).is_none()
        };
        let p = place.pos;
        let Some(pos) = [
            p,
            p.offset(0, away),
            p.offset(-1, 0),
            p.offset(1, 0),
            p.offset(0, -away),
        ]
        .into_iter()
        .find(|p| free(*p)) else {
            return;
        };
        crowd.push(CampWalker {
            route,
            pos,
            background: class_of(route),
            facing_right: place.facing_right,
            activity: place.does,
        });
    }

    /// Whoever is at a lane, in order, with what they are there for. When
    /// the first of a pair has signed on with the looter the other takes
    /// the shovel.
    fn hands_at(&self, lane: Lane, trade: Trade) -> Vec<(usize, Trade)> {
        let second = match trade {
            Trade::Open => Some(Trade::Carry),
            Trade::Explore
                if self.wanderers.opened.contains_key(&lane.mound)
                    && (!self.starter_field() || lane.n <= RULES.openers) =>
            {
                Some(Trade::Mind)
            }
            _ => None,
        };
        let there = |n: usize| !self.walker_recruited(self.route_of(n));
        let mut out = Vec::new();
        if there(lane.n) {
            out.push((lane.n, trade));
        }
        if let Some(second) = second.filter(|_| there(lane.n + MATE)) {
            let does = if out.is_empty() { trade } else { second };
            out.push((lane.n + MATE, does));
        }
        out
    }

    fn lane_crowd(&self, lane: Lane, ground: u64, pitches: &[usize], crowd: &mut Vec<CampWalker>) {
        let (day, t) = ((self.turn() / DAY), turn_of_day(self.turn()));
        let trade = self.trade_of(lane, ground, pitches, day);
        if trade == Trade::Pass {
            return self.passer(lane.n, lane.mouth, &RULES.barrow, crowd);
        }
        for (n, trade) in self.hands_at(lane, trade) {
            let plan = self.plan(lane, trade, ground, day);
            let mut place = plan.at(t);
            if place.inside.is_some() {
                continue;
            }
            if place.does == Activity::Unearth && self.at_stone(lane.mound) {
                place.does = Activity::Break;
            }
            if let Some(walk) = self.leaving(lane, place.pos) {
                place = walk;
            }
            self.stand_there(self.route_of(n), place, 1, crowd);
        }
    }

    /// Somebody got to leave a cairn is on the way to other ground.
    fn leaving(&self, lane: Lane, to: GridPos) -> Option<Place> {
        let since = *self.wanderers.aside.get(&lane.n)?;
        let gone = (self.turn() - since) as usize;
        if gone > 90 || !self.gave_way(lane.n) {
            return None;
        }
        let door = [(1, 1), (-1, 1), (0, 1), (2, 1)].map(|(x, y)| lane.mouth.offset(x, y));
        let from = door.into_iter().find(|p| self.bare_ground(*p))?;
        let way = self.way_over(from, to)?;
        let next = *way.get(gone + 1)?;
        Some(Place {
            pos: way[gone],
            does: Activity::Walking,
            facing_right: next.x >= way[gone].x,
            inside: None,
        })
    }

    fn at_stone(&self, mound: usize) -> bool {
        self.seal_of(mound)
            .is_some_and(|s| self.structure(s).kind == StructureKind::Capstone)
    }

    /// The looter has come down after somebody.
    fn one_below(&self) -> Option<(usize, Place)> {
        let mound = (self.zone_at(self.player().pos) as usize).checked_sub(1)?;
        let lane = self.lanes().find(|l| l.mound == mound)?;
        let ground = self.ground_seed();
        let day = self.turn() / DAY;
        if self.trade_of(lane, ground, &self.pitches(ground), day) != Trade::Explore {
            return None;
        }
        let Some(&(n, Trade::Explore)) = self.hands_at(lane, Trade::Explore).first() else {
            return None;
        };
        let plan = self.plan(lane, Trade::Explore, ground, day);
        let (gone, all) = plan.at(turn_of_day(self.turn())).inside?;
        let foot = GridPos::new(CRYPTS, lane.mouth.x, lane.mouth.y);
        let zone = self.zone_at(foot);
        let ok = |p: GridPos| self.is_passable(p) && self.zone_at(p) == zone;
        let way = farthest(foot, &ok, DEEP)?;
        let last = way.len() - 1;
        let back = (all - gone.min(all)) as usize;
        let i = (gone as usize).min(back).min(last);
        let there = i == last;
        let next = if there {
            way[i].offset(1, 0)
        } else if (gone as usize) < back {
            way[i + 1]
        } else {
            way[i.saturating_sub(1)]
        };
        let place = Place {
            pos: way[i],
            does: if there {
                Activity::Search
            } else {
                Activity::Walking
            },
            facing_right: next.x >= way[i].x,
            inside: None,
        };
        Some((self.route_of(n), place))
    }

    // ---- what they leave on the ground -----------------------------------

    /// Pits, spoil and fires round about, whether they are in sight or not.
    pub fn wanderers_traces(&self) -> Vec<(GridPos, Trace)> {
        let mut out = Vec::new();
        let here = self.player().pos;
        if here.level != SURFACE || !self.has_wanderers() {
            return out;
        }
        let ground = self.ground_seed();
        let pitches = self.pitches(ground);
        let (day, t) = ((self.turn() / DAY), turn_of_day(self.turn()));
        for lane in self.lanes().filter(|l| l.mouth.distance(here) < NEAR) {
            if let Some(before) = day.checked_sub(1) {
                let trade = self.trade_of(lane, ground, &pitches, before);
                if trade == Trade::Dig && !self.gave_way(lane.n) {
                    let plan = self.plan(lane, trade, ground, before);
                    out.extend(plan.pits.iter().map(|p| (p.at, Trace::Old)));
                }
            }
            let trade = self.trade_of(lane, ground, &pitches, day);
            let hands = self.hands_at(lane, trade);
            if trade == Trade::Pass {
                continue;
            }
            let plan = self.plan(lane, trade, ground, day);
            // What was dug before the looter sent them here is not there.
            let from = match self.wanderers.aside.get(&lane.n) {
                Some(&at) if self.gave_way(lane.n) && at / DAY == day => turn_of_day(at),
                _ => 0,
            };
            for p in plan.pits.iter().filter(|p| p.from < t && p.until > from) {
                let gone = (t - p.from).min(p.until - p.from) * 4 / (p.until - p.from).max(1);
                out.push((p.at, Trace::Pit(gone.min(3) as u8)));
            }
            if let Some(heap) = plan.heap {
                let done = match self.seal_of(lane.mound).map(|s| self.structure(s)) {
                    Some(st) => 100 * st.work_done / st.work_total.max(1),
                    None if self.wanderers.opened.contains_key(&lane.mound) => 100,
                    None => 0,
                };
                if done > 0 {
                    out.push((heap, Trace::Heap((done / 40).min(2) as u8)));
                }
            }
            let night = !(RULES.hours.0..RULES.hours.1).contains(&t);
            if let Some(fire) = plan.fire.filter(|_| night && !hands.is_empty()) {
                out.push((fire, Trace::Fire));
            }
        }
        out.retain(|(p, _)| self.bare_ground(*p));
        out
    }

    /// The light of their fires after dark, and of the torch of whoever is
    /// under the same mound as the looter.
    pub(crate) fn wanderers_fires(&self) -> Vec<(GridPos, i32)> {
        if !self.has_wanderers() {
            return Vec::new();
        }
        if self.player().pos.level == CRYPTS {
            let torch = self.one_below();
            return torch
                .map(|(_, place)| (place.pos, RULES.torch))
                .into_iter()
                .collect();
        }
        let t = turn_of_day(self.turn());
        if (RULES.hours.0..RULES.hours.1).contains(&t) {
            return Vec::new();
        }
        let fires = self.wanderers_traces().into_iter();
        fires
            .filter(|(_, what)| *what == Trace::Fire)
            .map(|(p, _)| (p, RULES.fire_light))
            .collect()
    }

    /// What somebody has done to a patch of ground, in words.
    pub fn wanderers_mark(&self, at: GridPos) -> Option<&'static str> {
        let looks = &WORDS.looks;
        let (_, what) = self
            .wanderers_traces()
            .into_iter()
            .find(|(p, _)| *p == at)?;
        Some(match what {
            Trace::Pit(_) => &looks.pit,
            Trace::Old => &looks.old,
            Trace::Heap(_) => &looks.heap,
            Trace::Fire => &looks.fire,
        })
    }

    /// Why the looter does not dig where one of them has.
    pub(crate) fn dug_by_others(&self, at: GridPos) -> Option<&'static str> {
        self.wanderers_mark(at).map(|_| WORDS.pit.as_str())
    }

    // ---- what comes of it ------------------------------------------------

    /// The work that went on while time passed, from `before` until now.
    pub(crate) fn wanderers_turn(&mut self, before: u64, events: &mut Vec<Event>) {
        if !self.has_wanderers() {
            return;
        }
        if self.wanderers.visit != self.camp.visit {
            self.wanderers = Wanderers {
                visit: self.camp.visit,
                ..Default::default()
            };
        }
        let now = self.turn();
        let t = turn_of_day(now);
        if !(RULES.hours.0..RULES.hours.1).contains(&t) {
            return;
        }
        let ground = self.ground_seed();
        let pitches = self.pitches(ground);
        let day = self.turn() / DAY;
        let lanes: Vec<Lane> = self.lanes().filter(|l| pitches.contains(&l.n)).collect();
        for lane in lanes {
            if self.trade_of(lane, ground, &pitches, day) == Trade::Open
                && !self.hands_at(lane, Trade::Open).is_empty()
            {
                self.work_at_the_door(lane, ground, before, now, events);
            }
        }
        if self.wanderers.took.len() < RULES.finds {
            self.first_pickings(ground, &pitches, day, t);
        }
    }

    fn work_at_the_door(
        &mut self,
        lane: Lane,
        ground: u64,
        before: u64,
        now: u64,
        events: &mut Vec<Event>,
    ) {
        let Some(id) = self.seal_of(lane.mound) else {
            return;
        };
        let stone = self.at_stone(lane.mound);
        let pace = if stone { RULES.pace.1 } else { RULES.pace.0 };
        let job = if stone {
            crate::task::Job::BreakCapstone
        } else {
            crate::task::Job::DigOut
        };
        let usual = job.spec().base_turns;
        let st = &mut self.structures[id.0 as usize];
        if st.work_total == 0 {
            st.work_total = if st.base_turns == 0 {
                usual
            } else {
                st.base_turns
            };
            let (least, most) = RULES.begun;
            let begun = least + roll(ground, BEGUN, lane.n as i32, 0) % (most - least + 1);
            st.work_done = st.work_total * begun / 100;
        }
        st.work_done += (now / pace - before.min(now) / pace) as u32;
        if st.work_done < st.work_total {
            return;
        }
        self.wanderers.opened.insert(lane.mound, now);
        for (n, _) in self.hands_at(lane, Trade::Open) {
            self.regular_dug(self.route_of(n));
        }
        if self.task.as_ref().is_some_and(|t| t.target == Some(id)) {
            self.task = None;
        }
        self.remove_structure(id);
        if self.is_visible(lane.mouth) || self.player().pos.distance(lane.mouth) <= 2 {
            let line = if stone { &WORDS.broken } else { &WORDS.opened };
            let hands = self.hands_at(lane, Trade::Explore);
            let who = hands.first().map_or(lane.n, |h| h.0);
            let name = self.walker_name(self.route_of(who));
            events.push(Event::Message(line.replace("{name}", &name)));
            self.refresh_sight();
        }
    }

    /// Somebody who comes up out of a mound nothing guards has been into
    /// the first box, unless the looter was down there with them.
    fn first_pickings(&mut self, ground: u64, pitches: &[usize], day: u64, t: u64) {
        let here = self.player().pos;
        let below = if here.level == CRYPTS {
            self.zone_at(here) as usize
        } else {
            0
        };
        let found = self.lanes().find(|&lane| {
            self.mounds[lane.mound].1 != MoundState::Plundered
                && below != lane.mound + 1
                && !self.wanderers.took.contains_key(&lane.n)
                && self.trade_of(lane, ground, pitches, day) == Trade::Explore
                && !self.walker_recruited(self.route_of(lane.n))
                && self.stirs_below(lane.mound).is_empty()
                && self.plan(lane, Trade::Explore, ground, day).at(t).does == Activity::Sort
        });
        if let Some(lane) = found {
            let took = self.skim_burial(lane.mound).unwrap_or(0);
            self.wanderers.took.insert(lane.n, took * 10);
            self.regular_dug(self.route_of(lane.n));
        }
    }

    // ---- what they say ---------------------------------------------------

    fn lane_of(&self, route: usize) -> Option<Lane> {
        let n = route & LANE & !MATE;
        self.lanes().find(|l| l.n == n)
    }

    fn work_line<'a>(&self, w: &CampWalker, lines: &'a [String]) -> &'a str {
        let n = roll(self.ground_seed(), LINE, w.route as i32, w.activity as i32);
        &lines[n as usize % lines.len()]
    }

    /// The caption and the greeting of somebody at work.
    pub(crate) fn work_words(&self, w: &CampWalker) -> Option<(&'static str, &'static str)> {
        let work = WORDS.work.get(&w.activity)?;
        Some((&work.caption, self.work_line(w, &work.greet)))
    }

    /// What a talk calls somebody who is not only passing.
    pub(crate) fn work_place(&self, w: &CampWalker) -> Option<&'static str> {
        WORDS.work.get(&w.activity).map(|_| WORDS.out.as_str())
    }

    /// Ask about the field only after exploring several different upper
    /// crypts. Seeing the mounds on the surface does not count. Old saves
    /// may have the camp at level 2 instead of a lower floor.
    fn deeper_mouth(&self, speaker: &CampWalker) -> Option<GridPos> {
        if speaker.pos.level != SURFACE
            || !self.starter_field()
            || !self.is_lower_cairn_level(CRYPTS + 1)
        {
            return None;
        }
        first_field_member(speaker.route)?;
        let upper = &self.levels[CRYPTS];
        let lower = &self.levels[CRYPTS + 1];
        if self
            .mounds()
            .iter()
            .filter(|(p, _)| upper.is_remembered(p.x, p.y))
            .take(RULES.lead_after)
            .count()
            < RULES.lead_after
        {
            return None;
        }
        // Consult paired stairs, not the maze rumour table. Never reveal
        // tiles, move a marker, roll dice or change a worker's plans.
        crate::validate::ways_down(self)
            .into_iter()
            .filter_map(|(x, y)| {
                let zone = upper.zone(x, y);
                let mound = usize::from(zone.checked_sub(1)?);
                let mouth = self.mounds().get(mound)?.0;
                (lower.tile(x, y) == Tile::StairsUp
                    && lower.zone(x, y) == zone
                    && !upper.is_remembered(x, y)
                    && !lower.is_remembered(x, y)
                    && !self.keeper_sealed(mound))
                .then_some(mouth)
            })
            .min_by_key(|mouth| mouth.distance(speaker.pos))
    }

    pub(crate) fn deeper_question(&self, speaker: &CampWalker) -> Option<&'static str> {
        self.deeper_mouth(speaker)
            .map(|_| WORDS.deeper.ask.as_str())
    }

    pub(crate) fn deeper_answer(&self, speaker: &CampWalker) -> Option<String> {
        let mouth = self.deeper_mouth(speaker)?;
        let from = speaker.pos;
        let distance = from.distance(mouth);
        let step = RULES.lead_paces;
        let t = &WORDS.deeper;
        if distance <= step {
            return Some(t.near.clone());
        }
        let way = crate::camp::compass(mouth.x - from.x, mouth.y - from.y);
        let paces = ((distance + step / 2) / step) * step;
        let text = if matches!(speaker.activity, Activity::Probe | Activity::Dig) {
            &t.probe
        } else {
            &t.word
        };
        Some(
            text.replace("{way}", way)
                .replace("{paces}", &paces.to_string()),
        )
    }

    /// What the looter can ask somebody about the work in hand.
    pub(crate) fn work_question(&self, w: &CampWalker) -> Option<&'static str> {
        WORDS.work.get(&w.activity).map(|work| work.ask.as_str())
    }

    /// A true answer: what stirs in a mound, how long a door will hold,
    /// or where there is a grave that nothing marks.
    pub(crate) fn work_answer(&self, w: &CampWalker, friendly: bool) -> Option<String> {
        use Activity::*;
        let lane = self.lane_of(w.route)?;
        let t = &*WORDS;
        Some(match w.activity {
            Probe | Dig => {
                let soft = self
                    .engines
                    .unmarked
                    .iter()
                    .filter(|u| !u.found && !u.open && u.at.distance(w.pos) < 70)
                    .min_by_key(|u| u.at.distance(w.pos));
                match soft {
                    Some(u) => {
                        let way = crate::camp::compass(u.at.x - w.pos.x, u.at.y - w.pos.y);
                        let line = if friendly {
                            &t.dig.friend
                        } else {
                            &t.dig.stranger
                        };
                        line.replace("{way}", way)
                            .replace("{paces}", &u.at.distance(w.pos).to_string())
                    }
                    None => self.work_line(w, &t.dig.nothing).to_string(),
                }
            }
            Unearth | Break | Carry => {
                let st = self.structure(self.seal_of(lane.mound)?);
                let pace = if st.kind == StructureKind::Capstone {
                    RULES.pace.1
                } else {
                    RULES.pace.0
                };
                let left = u64::from(st.work_total.saturating_sub(st.work_done)) * pace;
                t.open
                    .replace("{time}", &crate::road::duration(left.max(6)))
            }
            Ready => t.shut.clone(),
            Mind | Search | Sort | Wary => self.told_of_inside(lane),
            Camp => self.work_line(w, &t.camp).to_string(),
            _ => return None,
        })
    }

    fn told_of_inside(&self, lane: Lane) -> String {
        let t = &WORDS.inside;
        let rooms = match self.mound_info(lane.mound).map_or(1, |i| i.chambers) {
            0 | 1 => t.one.clone(),
            n => t.many.replace("{n}", &n.to_string()),
        };
        let dead = self.stirs_below(lane.mound);
        let line = if !dead.is_empty() {
            &t.dead
        } else if self.wanderers.took.get(&lane.n).is_some_and(|n| *n > 0) {
            &t.took
        } else if self.mounds[lane.mound].1 == MoundState::Plundered {
            &t.robbed
        } else {
            &t.quiet
        };
        let names: Vec<String> = dead
            .iter()
            .take(2)
            .map(|n| crate::band::with_article(n))
            .collect();
        let took = self.wanderers.took.get(&lane.n).copied().unwrap_or(0);
        line.replace("{chambers}", &rooms)
            .replace("{dead}", &names.join(&WORDS.and))
            .replace("{silver}", &silver(took))
    }

    // ---- whose cairn it is -----------------------------------------------

    /// The lane of somebody who holds a cairn worth asking for.
    fn holds_a_cairn(&self, route: usize) -> Option<Lane> {
        let lane = self.lane_of(route)?;
        let ground = self.ground_seed();
        let theirs = self.pitches(ground).contains(&lane.n);
        (theirs && !self.gave_way(lane.n)).then_some(lane)
    }

    /// The actual seal this pair is still working on.
    pub(crate) fn walker_seal(&self, route: usize) -> Option<StructureId> {
        let lane = self.holds_a_cairn(route)?;
        self.seal_of(lane.mound)
    }

    /// The question that opens the haggling, for somebody at a cairn.
    pub(crate) fn claim_question(&self, route: usize) -> Option<&'static str> {
        self.holds_a_cairn(route).map(|_| WORDS.claim.ask.as_str())
    }

    /// Their price, and the two ways to answer it.
    pub(crate) fn claim_terms(
        &self,
        who: Partner,
        friendly: bool,
        replies: &mut Vec<Reply>,
    ) -> Option<String> {
        let Partner::Walker(_, route) = who else {
            return None;
        };
        let lane = self.holds_a_cairn(route)?;
        let w = &WORDS.claim;
        let (friend, stranger, tier) = RULES.claim;
        let base = if friendly { friend } else { stranger };
        let price = base + tier * u32::from(self.mound_info(lane.mound)?.tier);
        let say = |s: &str| s.replace("{price}", &silver(price));
        replies.push(who.payment(
            &say(&w.pay),
            Offer::StandAside(price),
            self.purse() >= price,
        ));
        if self.wanderers.stood.contains(&lane.n) {
            return Some(say(&w.stood));
        }
        let mut stare = who.offer(&w.stare, Offer::StareDown);
        let difficulty = if friendly {
            RULES.stare.0
        } else {
            RULES.stare.1
        };
        stare.check = Some(self.deal_preview(crate::rules::Skill::Guts, difficulty));
        replies.push(stare);
        Some(say(&w.terms))
    }

    /// They pack up. `said` is their answer to the looter.
    pub(crate) fn leave_the_cairn(
        &mut self,
        route: usize,
        paid: bool,
        events: &mut Vec<Event>,
    ) -> String {
        let Some(lane) = self.lane_of(route) else {
            return String::new();
        };
        let now = self.turn();
        self.wanderers.visit = self.camp.visit;
        self.wanderers.aside.insert(lane.n, now);
        let w = &WORDS.claim;
        let gone = w.gone.replace("{name}", &self.walker_name(route));
        events.push(Event::Message(gone));
        if paid { &w.paid } else { &w.left }.clone()
    }

    /// The looter's stare did not do it, and will not do it again.
    pub(crate) fn stand_their_ground(&mut self, route: usize) {
        self.wanderers.visit = self.camp.visit;
        if let Some(lane) = self.lane_of(route) {
            self.wanderers.stood.insert(lane.n);
        }
    }

    /// For the test scripts. "at N" moves the clock to that turn of the
    /// day, "to probe" goes to the next test of the turf. "to dig",
    /// "to open", "to explore" and "to camp" put the looter
    /// by somebody at that kind of work, "under" beneath the last mound,
    /// and "still" kills whatever lives under it. Tells who is in sight
    /// and what they have dug.
    pub fn qa_wanderers(&mut self, what: &str) -> String {
        // Simulate the remembered upper landings without revealing any
        // lower stairs. The scripted run then uses the real dialogue.
        if what == "landings" && self.starter_field() {
            for &(mouth, _) in self.mounds.iter().take(RULES.lead_after) {
                self.levels[CRYPTS].remember_at(mouth.x, mouth.y);
            }
        }
        let before = self.turn();
        let mut events = Vec::new();
        if let Some(t) = what.strip_prefix("at ").and_then(|t| t.parse::<u64>().ok()) {
            let today = before - turn_of_day(before) + t;
            self.qa_clock_to(if today < before { today + DAY } else { today });
        }
        self.wanderers_turn(before, &mut events);
        let ground = self.ground_seed();
        let (pitches, day) = (self.pitches(ground), self.turn() / DAY);
        let mut t = turn_of_day(self.turn());
        let wanted = match what {
            "to probe" | "to dig" => Some(Trade::Dig),
            "to open" => Some(Trade::Open),
            "to explore" => Some(Trade::Explore),
            _ => None,
        };
        let here = self.player().pos;
        if let Some(wanted) = wanted {
            let mut lanes: Vec<Lane> = self
                .lanes()
                .filter(|l| self.trade_of(*l, ground, &pitches, day) == wanted)
                .collect();
            lanes.sort_by_key(|l| l.mouth.distance(here));
            if let Some(&lane) = lanes.first() {
                let plan = self.plan(lane, wanted, ground, day);
                if what == "to probe" && plan.at(t).does != Activity::Probe {
                    if let Some(next) = plan
                        .legs
                        .iter()
                        .filter(|l| l.does == Activity::Probe)
                        .map(|l| l.at + l.way.len() as u64 - 1)
                        .find(|&at| at >= t)
                    {
                        let now = self.turn();
                        self.qa_clock_to(day * DAY + next);
                        self.wanderers_turn(now, &mut events);
                        t = next;
                    }
                }
                let place = plan.at(t);
                let by = [(-1, 1), (0, 1), (-2, 1), (1, 2), (0, 2), (2, 2)]
                    .map(|(x, y)| place.pos.offset(x, y));
                let free = by.into_iter().find(|p| {
                    self.bare_ground(*p)
                        && self.creature_can_enter(*p)
                        && self.actor_at(*p).is_none()
                });
                if let Some(p) = free {
                    self.player_mut().pos = p;
                }
            }
        }
        let near = self.lanes().min_by_key(|l| {
            let p = GridPos::new(here.level, l.mouth.x, l.mouth.y);
            p.distance(here)
        });
        if let Some(lane) = near {
            if what == "under" {
                self.player_mut().pos = GridPos::new(CRYPTS, lane.mouth.x, lane.mouth.y);
            }
            if what == "still" {
                let zone = lane.mound as u16 + 1;
                for n in 1..self.actors.len() {
                    if self.actors[n].pos.level == CRYPTS
                        && self.zone_at(self.actors[n].pos) == zone
                    {
                        self.actors[n].alive = false;
                    }
                }
            }
        }
        self.refresh_sight();
        let who = self
            .walkers()
            .into_iter()
            .map(|w| format!("{:?} {},{}", w.activity, w.pos.x, w.pos.y));
        let here = self.player().pos;
        let marks = self
            .wanderers_traces()
            .into_iter()
            .filter(|(p, _)| p.distance(here) < 30)
            .map(|(p, what)| format!("{what:?} {},{}", p.x, p.y));
        let said = events.into_iter().filter_map(|e| match e {
            Event::Message(m) => Some(format!("said {m}")),
            _ => None,
        });
        who.chain(marks).chain(said).collect::<Vec<_>>().join(" / ")
    }
}

/// The shortest way from `from` over tiles that are `ok` to the first that
/// is `there`, given with how far it is.
fn walk(
    from: GridPos,
    ok: &impl Fn(GridPos) -> bool,
    there: impl Fn(GridPos, usize) -> bool,
) -> Option<Vec<GridPos>> {
    let mut before = HashMap::from([(from, (from, 0usize))]);
    let mut queue = VecDeque::from([from]);
    while let Some(p) = queue.pop_front() {
        let far = before[&p].1;
        if there(p, far) {
            let mut way = vec![p];
            let mut at = p;
            while at != from {
                at = before[&at].0;
                way.push(at);
            }
            way.reverse();
            return Some(way);
        }
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let q = p.offset(dx, dy);
            if !before.contains_key(&q) && ok(q) {
                before.insert(q, (p, far + 1));
                queue.push_back(q);
            }
        }
    }
    None
}

/// The way to a place as far in as somebody goes, or to the end of it.
fn farthest(from: GridPos, ok: &impl Fn(GridPos) -> bool, most: usize) -> Option<Vec<GridPos>> {
    let best = std::cell::Cell::new((0, from));
    let full = walk(from, ok, |p, far| {
        if far > best.get().0 {
            best.set((far, p));
        }
        far >= most
    });
    let (far, end) = best.get();
    full.or_else(|| (far > 0).then(|| walk(from, ok, |p, _| p == end)).flatten())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::Next;
    use crate::schedule::TURN;
    use crate::{Background, ItemKind, ItemLocation};

    fn field() -> World {
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        w.no_wandering = true;
        w.wanderers_turn(0, &mut Vec::new());
        w
    }

    fn at(w: &mut World, pos: GridPos, turn: u64) {
        w.player_mut().pos = pos;
        w.time = turn * TURN;
        w.refresh_sight();
    }

    /// Somebody with this trade, near enough to look at in the middle of
    /// their day.
    fn lane_with(w: &World, trade: Trade) -> Lane {
        let ground = w.ground_seed();
        let pitches = w.pitches(ground);
        let day = w.turn() / DAY;
        let found = w
            .lanes()
            .find(|l| w.trade_of(*l, ground, &pitches, day) == trade);
        found.unwrap_or_else(|| panic!("nobody to {trade:?}"))
    }

    fn step_beside(w: &mut World, p: GridPos) {
        let spot = crate::Dir8::ALL
            .into_iter()
            .map(|d| p.offset(d.delta().0, d.delta().1))
            .find(|q| w.is_passable(*q) && w.bare_ground(*q))
            .unwrap();
        w.player_mut().pos = spot;
        w.refresh_sight();
    }

    #[test]
    fn moor_walkers_follow_clear_lanes_and_stay_out_of_the_fog() {
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        let post = w.player().pos;
        let first = w.walkers()[0];
        assert!(first.route >= 20);
        assert_eq!(first.pos.y, post.y - 3);
        assert!(w.route_to(first.pos.x, first.pos.y).is_some());
        let mut previous = first;
        let mut turned = false;
        for turn in 1..=RULES.trail.len() * 2 {
            w.time = turn as u64 * crate::schedule::TURN;
            let crowd = w.walkers();
            let next = crowd[0];
            assert_eq!(first.route, next.route);
            assert!(next.pos.is_adjacent(previous.pos));
            assert_ne!(next.pos, previous.pos);
            assert_eq!(next.facing_right, next.pos.x > previous.pos.x);
            turned |= next.facing_right != first.facing_right;
            for (j, walker) in crowd.iter().enumerate() {
                let p = walker.pos;
                assert!(w.is_visible(p) && w.is_passable(p));
                assert!(!w.current_level().cell(p.x, p.y).unwrap().has_entities());
                assert_eq!(w.actor_at(p), None);
                assert!(!crowd[..j]
                    .iter()
                    .any(|a| a.pos == p || a.route == walker.route));
            }
            previous = next;
        }
        assert!(turned);
        let p = previous.pos;
        w.player_mut().pos = p;
        w.refresh_sight();
        assert!(!w.walkers().iter().any(|a| a.pos == p));
        w.player_mut().pos = post;
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(p))
            .unwrap();
        w.refresh_sight();
        assert!(!w.walkers().iter().any(|a| a.pos == p));
        let far = w
            .mounds()
            .iter()
            .step_by(RULES.every)
            .max_by_key(|(mouth, _)| mouth.distance(post))
            .unwrap()
            .0;
        w.player_mut().pos = far.offset(0, 2);
        w.refresh_sight();
        let far_crowd = w.walkers();
        assert!(far_crowd.iter().any(|a| a.pos.distance(far) <= 5));
        assert!(far_crowd
            .iter()
            .all(|a| a.route != first.route && w.is_visible(a.pos)));
        w.player_mut().pos = post;
        w.refresh_sight();
        w.camp.visit += 1;
        let new_visit = w.walkers()[0];
        assert_ne!(new_visit.route, first.route);
        w.region.as_mut().unwrap().here += 1;
        assert_ne!(w.walkers()[0].route, new_visit.route);
        w.player_mut().pos.level = 1;
        assert!(w.walkers().is_empty());
    }

    #[test]
    fn first_field_counts_both_of_a_pair_even_when_one_is_below() {
        let mut w = field();
        let roster = |w: &World| {
            let ground = w.ground_seed();
            let pitches = w.pitches(ground);
            let mut ids = BTreeSet::from([first_field_member(w.route_of(0)).unwrap()]);
            for lane in w.lanes() {
                let trade = w.trade_of(lane, ground, &pitches, w.turn() / DAY);
                for (n, _) in w.hands_at(lane, trade) {
                    let id = first_field_member(w.route_of(n)).unwrap();
                    assert!(ids.insert(id), "two assignments for {id}");
                }
            }
            ids
        };
        assert_eq!(RULES.first_limit, 10);
        assert_eq!(roster(&w), (0..10).collect());
        lane_with(&w, Trade::Dig);
        lane_with(&w, Trade::Explore);
        let opener = lane_with(&w, Trade::Open);
        let door = w.walker_seal(w.route_of(opener.n)).unwrap();
        assert_eq!(w.walker_seal(w.route_of(opener.n + MATE)), Some(door));
        w.time = 300 * TURN;
        w.wanderers_turn(300, &mut Vec::new());
        w.time = (RULES.hours.1 - 1) * TURN;
        w.wanderers_turn(300, &mut Vec::new());
        assert!(w.structure(door).gone);
        assert_eq!(w.walker_seal(w.route_of(opener.n)), None);
        // A pre-cap save can have extra opened doors. None can supply
        // an eleventh person when the next day's jobs are handed out.
        for m in 0..w.mounds().len() {
            w.wanderers.opened.insert(m, w.turn());
        }
        for day in 1..=4 {
            w.time = (day * DAY + 300) * TURN;
            assert_eq!(roster(&w), (0..10).collect());
        }
    }

    #[test]
    fn nobody_is_working_an_unassigned_door_on_the_first_field() {
        let mut w = field();
        let occupied: BTreeSet<_> = w
            .lanes()
            .filter_map(|l| w.walker_seal(w.route_of(l.n)))
            .collect();
        assert_eq!(occupied.len(), RULES.openers);
        let doors: Vec<_> = (0..w.mounds().len()).filter_map(|m| w.seal_of(m)).collect();
        assert!(doors.len() > occupied.len());
        w.time = 300 * TURN;
        w.wanderers_turn(0, &mut Vec::new());
        for id in doors {
            let st = w.structure(id);
            assert_eq!(st.work_done > 0 || st.gone, occupied.contains(&id));
        }
    }

    #[test]
    fn a_field_has_people_at_every_kind_of_work() {
        let mut w = field();
        // The second cairn scatter still has the full complement.
        w.region.as_mut().unwrap().here = 1;
        assert!(!w.starter_field());
        assert_eq!(w.lanes().count(), w.mounds().len().div_ceil(RULES.every));
        let ground = w.ground_seed();
        let pitches = w.pitches(ground);
        assert_eq!(pitches.len(), RULES.openers);
        let mut count: HashMap<Trade, u32> = HashMap::new();
        for lane in w.lanes() {
            *count
                .entry(w.trade_of(lane, ground, &pitches, 0))
                .or_default() += 1;
        }
        assert!(count[&Trade::Dig] >= 6, "{count:?}");
        assert!(count[&Trade::Explore] >= 1, "{count:?}");
        assert!(count[&Trade::Open] >= 2, "{count:?}");
        assert!(count[&Trade::Pass] >= 2, "{count:?}");
    }

    #[test]
    fn everybody_walks_where_they_go_a_step_at_a_time() {
        let w = field();
        let ground = w.ground_seed();
        let pitches = w.pitches(ground);
        for lane in w.lanes() {
            let trade = w.trade_of(lane, ground, &pitches, 0);
            for (_, trade) in w.hands_at(lane, trade) {
                if trade == Trade::Pass {
                    continue;
                }
                let plan = w.plan(lane, trade, ground, 0);
                let mut last = plan.at(0);
                assert_eq!(last.does, Activity::Camp);
                for t in 1..DAY {
                    let now = plan.at(t);
                    assert!(
                        now.pos == last.pos || now.pos.is_adjacent(last.pos),
                        "{trade:?} of {}: {:?} to {:?} at {t}",
                        lane.n,
                        last.pos,
                        now.pos
                    );
                    assert!(
                        w.bare_ground(now.pos) || now.pos == lane.mouth,
                        "{trade:?} at {:?}",
                        now.pos
                    );
                    last = now;
                }
                assert_eq!(last.does, Activity::Camp);
            }
        }
    }

    #[test]
    fn a_first_field_digger_probes_each_site_before_cutting_the_turf() {
        let mut w = field();
        let lane = lane_with(&w, Trade::Dig);
        let ground = w.ground_seed();
        let plan = w.plan(lane, Trade::Dig, ground, 0);
        assert!(!plan.pits.is_empty());
        for pit in &plan.pits {
            let dig = pit.from - 1;
            let start = dig - RULES.probe;
            let place = plan.at(start);
            assert_ne!(plan.at(start - 1).does, Activity::Probe);
            assert!(place.pos.is_adjacent(pit.at));
            for t in start..dig {
                let p = plan.at(t);
                assert_eq!(p.does, Activity::Probe);
                assert_eq!(p.pos, place.pos);
                assert!(p.facing_right);
            }
            assert_eq!(plan.at(dig).does, Activity::Dig);
            assert_eq!(plan.at(dig).pos, place.pos);
        }
        let pit = &plan.pits[0];
        at(&mut w, pit.at.offset(0, 1), pit.from - 2);
        assert!(w.wanderers_mark(pit.at).is_none());
        let probe = w
            .walkers()
            .into_iter()
            .find(|p| p.route == w.route_of(lane.n))
            .unwrap();
        assert_eq!(probe.activity, Activity::Probe);
        assert!(w.walker_description(probe).contains("Probing the turf"));
        assert!(w.work_answer(&probe, true).is_some());

        // The schedule on the other fields still starts with the spade.
        w.region.as_mut().unwrap().here = 1;
        let other = w.plan(lane, Trade::Dig, ground, 0);
        assert!(other.legs.iter().all(|l| l.does != Activity::Probe));
        assert_eq!(other.pits[0].from + RULES.probe, pit.from);
    }

    #[test]
    fn a_named_digger_gives_a_true_optional_lead_without_revealing_the_map() {
        use crate::conversations::{Speaker, Subject};
        use crate::dialogue::Topic;
        let mut w = field();
        w.qa_wanderers("to probe");
        let speaker = w
            .walkers()
            .into_iter()
            .find(|a| a.activity == Activity::Probe && w.player().pos.is_adjacent(a.pos))
            .expect("a named digger by the player");
        let who = Speaker::Walker(speaker.pos);
        let topic = Subject::DeeperCairn(speaker.route);
        for i in 0..RULES.lead_after {
            assert!(w.deeper_question(&speaker).is_none());
            assert!(w.visit(who, &topic).is_none());
            let p = w.mounds[i].0;
            w.levels[CRYPTS].remember_at(p.x, p.y);
        }
        let before = postcard::to_allocvec(&w).unwrap();
        let page = w.visit(who, &Subject::More).unwrap();
        let ask = page
            .replies
            .iter()
            .find(|r| r.words == WORDS.deeper.ask)
            .unwrap();
        assert_eq!(ask.next, Next::Page(Topic::Visit(who, topic.clone())));
        assert!(page
            .replies
            .iter()
            .any(|r| matches!(r.next, Next::Page(Topic::Visit(_, Subject::Work)))));
        let answer = w.visit(who, &topic).unwrap();
        let target = w.deeper_mouth(&speaker).unwrap();
        let from = speaker.pos;
        let d = from.distance(target);
        assert!(answer.line.contains("second stair") && !answer.line.contains('{'));
        if d > RULES.lead_paces {
            assert!(answer
                .line
                .contains(crate::camp::compass(target.x - from.x, target.y - from.y)));
            let stated = answer
                .line
                .split_whitespace()
                .find_map(|s| s.parse::<u32>().ok())
                .unwrap();
            assert!(stated.abs_diff(d) <= RULES.lead_paces / 2);
        }
        assert_eq!(w.visit(who, &topic).unwrap().line, answer.line);
        assert!(w
            .visit(who, &Subject::DeeperCairn(speaker.route + 1))
            .is_none());
        assert!(w
            .visit(Speaker::Trader(crate::Trader::Keeper), &topic)
            .is_none());
        assert_eq!(postcard::to_allocvec(&w).unwrap(), before);

        let mut near = speaker;
        near.pos = target;
        assert_eq!(
            w.deeper_answer(&near).as_deref(),
            Some(WORDS.deeper.near.as_str())
        );
        let m = w.mounds().iter().position(|&(p, _)| p == target).unwrap();
        let slot = w.here_slot();
        w.story.keepers.sealed.push((slot, m as u16));
        assert_ne!(w.deeper_mouth(&speaker), Some(target));
        w.story.keepers.sealed.pop();
        let mut known = Vec::new();
        for (x, y) in crate::validate::ways_down(&w) {
            let zone = w.levels[CRYPTS].zone(x, y);
            let level = if known.is_empty() { CRYPTS + 1 } else { CRYPTS };
            w.levels[level].remember_at(x, y);
            known.push(w.mounds[usize::from(zone - 1)].0);
            assert!(!w.deeper_mouth(&speaker).is_some_and(|p| known.contains(&p)));
        }
        assert!(known.contains(&target));
        assert!(w.visit(who, &topic).is_none());
        assert!(w.deeper_question(&speaker).is_none());
    }

    #[test]
    fn lower_cairn_directions_belong_only_to_the_new_first_moor() {
        let mut w = field();
        w.qa_wanderers("to probe");
        w.qa_wanderers("landings");
        let mut speaker = w
            .walkers()
            .into_iter()
            .find(|a| a.activity == Activity::Probe)
            .unwrap();
        assert!(w.deeper_question(&speaker).is_some());
        let route = speaker.route;
        speaker.route = 0;
        assert!(w.deeper_question(&speaker).is_none());
        speaker.route = route;
        speaker.pos.level = CRYPTS;
        assert!(w.deeper_question(&speaker).is_none());
        speaker.pos.level = SURFACE;
        w.region.as_mut().unwrap().here = 1;
        assert!(w.deeper_question(&speaker).is_none());
        w.region.as_mut().unwrap().here = 0;
        w.camp.level = Some(2);
        assert!(w.deeper_question(&speaker).is_none());
    }

    #[test]
    fn pits_are_dug_between_the_mounds_and_are_there_the_next_day() {
        let mut w = field();
        let lane = lane_with(&w, Trade::Dig);
        let ground = w.ground_seed();
        let plan = w.plan(lane, Trade::Dig, ground, 0);
        assert!(plan.pits.len() >= 3, "{}", plan.pits.len());
        for p in &plan.pits {
            assert_eq!(w.zone_at(p.at), 0);
            assert!(w.mounds().iter().all(|m| m.0.distance(p.at) > 1));
        }
        let first = &plan.pits[0];
        let trace = |w: &World| {
            let mut all = w.wanderers_traces().into_iter();
            all.find(|(p, _)| *p == first.at).map(|(_, t)| t)
        };
        at(&mut w, first.at.offset(0, 1), first.from);
        assert_eq!(trace(&w), None);
        w.time = (first.from + 1) * TURN;
        assert_eq!(trace(&w), Some(Trace::Pit(0)));
        let digger = w
            .walkers()
            .into_iter()
            .find(|p| p.activity == Activity::Dig);
        let digger = digger.expect("somebody digs it");
        assert!(digger.pos.is_adjacent(first.at) && digger.facing_right);
        assert!(w.walker_description(digger).contains("trial pit"));
        w.time = (first.until + 5) * TURN;
        assert_eq!(trace(&w), Some(Trace::Pit(3)));
        // The looter finds the ground turned already.
        w.hand(crate::loot::Find::plain(ItemKind::Shovel), &mut Vec::new());
        assert!(!w.can_dig(first.at));
        assert!(w.wanderers_mark(first.at).is_some());
        // The next day it has slumped.
        w.time = (DAY + 10) * TURN;
        assert_eq!(trace(&w), Some(Trace::Old));
    }

    #[test]
    fn a_pair_gets_a_mound_open_and_one_goes_in() {
        let mut w = field();
        let lane = lane_with(&w, Trade::Open);
        let seal = w.seal_of(lane.mound).unwrap();
        let begun = w.structure(seal).work_done;
        assert_eq!(begun, 0, "nobody has started at dawn");
        let start = 300;
        at(&mut w, lane.mouth.offset(0, 2), start);
        w.wanderers_turn(start, &mut Vec::new());
        let crowd = w.walkers();
        let does = |a| crowd.iter().any(|w| w.activity == a);
        assert!(
            does(Activity::Unearth) || does(Activity::Break),
            "{crowd:?}"
        );
        assert!(does(Activity::Carry), "{crowd:?}");
        let (done, total) = {
            let st = w.structure(seal);
            (st.work_done, st.work_total)
        };
        assert!(done > 0 && done < total, "{done} of {total}");
        // A looter who takes up a tool there goes on from the same place.
        let stone = w.at_stone(lane.mound);
        let pace = if stone { RULES.pace.1 } else { RULES.pace.0 };
        let until = start + u64::from(total - done) * pace;
        w.time = until * TURN;
        let mut events = Vec::new();
        w.wanderers_turn(start, &mut events);
        assert!(w.structure(seal).gone && w.seal_of(lane.mound).is_none());
        assert!(events.iter().any(|e| matches!(e, Event::Message(_))));
        let crowd = w.walkers();
        let does = |a| crowd.iter().any(|w| w.activity == a);
        assert!(does(Activity::Mind), "{crowd:?}");
        w.time = (until + 5) * TURN;
        let crowd = w.walkers();
        let one = crowd.iter().find(|w| w.activity == Activity::Ready);
        assert!(one.is_some(), "{crowd:?}");
        // Under the mound, and the looter after them. The first look in is
        // cut short where something moves.
        w.time = (until + RULES.round.ready + 15) * TURN;
        assert!(w.walkers().iter().all(|w| w.activity != Activity::Ready));
        w.player_mut().pos = GridPos::new(CRYPTS, lane.mouth.x, lane.mouth.y);
        for a in &mut w.actors[1..] {
            a.alive = false;
        }
        w.time = (until + RULES.round.ready + 5) * TURN;
        w.refresh_sight();
        let below = w.walkers();
        assert_eq!(below.len(), 1, "{below:?}");
        assert_eq!(below[0].route, one.unwrap().route);
        // They have a torch, so they are seen from the dark.
        assert_eq!(w.wanderers_fires().len(), 1);
    }

    #[test]
    fn what_they_tell_of_a_mound_is_true() {
        let mut w = field();
        let ground = w.ground_seed();
        let pitches = w.pitches(ground);
        let lane = w
            .lanes()
            .find(|l| w.trade_of(*l, ground, &pitches, 0) == Trade::Explore)
            .unwrap();
        for a in &mut w.actors[1..] {
            a.alive = false;
        }
        let sort = RULES.hours.0 + 60 + RULES.round.ready + RULES.round.below + 20;
        at(&mut w, lane.mouth.offset(0, 2), sort);
        let who = |w: &World| {
            let route = w.route_of(lane.n);
            w.walkers().into_iter().find(|w| w.route == route)
        };
        let one = who(&w).unwrap();
        assert_eq!(one.activity, Activity::Sort);
        let quiet = w.work_answer(&one, true).unwrap();
        let foot = GridPos::new(CRYPTS, lane.mouth.x, lane.mouth.y);
        let post = crate::field::free_beside(&w, foot).unwrap();
        w.spawn_actor(crate::ActorKind::Ghoul, post).unwrap();
        let one = who(&w).unwrap();
        assert_eq!(one.activity, Activity::Wary);
        let told = w.work_answer(&one, true).unwrap();
        assert!(told.contains("a ghoul"), "{told}");
        assert!(!quiet.contains("ghoul"));
    }

    #[test]
    fn a_digger_knows_of_the_grave_nothing_marks() {
        let mut w = field();
        let lane = lane_with(&w, Trade::Dig);
        let plan = w.plan(lane, Trade::Dig, w.ground_seed(), 0);
        let first = &plan.pits[0];
        at(&mut w, first.at.offset(0, 1), first.from + 5);
        let digger = w
            .walkers()
            .into_iter()
            .find(|p| p.activity == Activity::Dig);
        let digger = digger.unwrap();
        w.engines.unmarked.truncate(1);
        w.engines.unmarked[0].at = digger.pos.offset(20, 0);
        let friend = w.work_answer(&digger, true).unwrap();
        assert!(friend.contains("20 paces east"), "{friend}");
        let stranger = w.work_answer(&digger, false).unwrap();
        assert!(stranger.contains("east") && !stranger.contains("20"));
        w.engines.unmarked[0].found = true;
        let nothing = w.work_answer(&digger, true).unwrap();
        assert!(WORDS.dig.nothing.contains(&nothing));
    }

    #[test]
    fn a_cairn_can_be_bought_off_a_pair_or_stared_out_of_them() {
        for pays in [true, false] {
            let mut w = field();
            let lane = lane_with(&w, Trade::Open);
            at(&mut w, lane.mouth.offset(0, 2), 300);
            w.wanderers_turn(300, &mut Vec::new());
            w.earn(500, &mut Vec::new());
            let route = w.route_of(lane.n);
            let one = w.walkers().into_iter().find(|w| w.route == route).unwrap();
            step_beside(&mut w, one.pos);
            let who = Partner::Walker(w.camp.visit, route);
            let ask = |w: &World| {
                let page = w.burglar_page(who, crate::burglars::Page::Claim, "")?;
                let acts = page.replies.into_iter().filter_map(|r| match r.next {
                    Next::Act(a) => Some(a),
                    _ => None,
                });
                Some(acts.collect::<Vec<_>>())
            };
            let offers = ask(&w).unwrap();
            assert_eq!(offers.len(), 2);
            let purse = w.purse();
            if pays {
                w.perform(offers[0]);
                assert!(w.purse() < purse);
            } else {
                // Until it works once: another looter each time.
                for _ in 0..60 {
                    let mut again = w.clone();
                    w.play_rng.next_u64();
                    again.play_rng = w.play_rng.clone();
                    again.perform(offers[1]);
                    if again.gave_way(lane.n) {
                        w = again;
                        break;
                    }
                    assert_eq!(ask(&again).unwrap().len(), 1, "one try only");
                    assert_eq!(again.purse(), purse);
                }
            }
            assert!(w.gave_way(lane.n));
            assert!(ask(&w).is_none());
            // They walk off, and dig somewhere else. The door keeps.
            let seal = w.seal_of(lane.mound).unwrap();
            let done = w.structure(seal).work_done;
            let now = w.turn();
            w.time = (now + 400) * TURN;
            w.wanderers_turn(now, &mut Vec::new());
            assert_eq!(w.structure(seal).work_done, done);
            let ground = w.ground_seed();
            let trade = w.trade_of(lane, ground, &w.pitches(ground), 0);
            assert_eq!(trade, Trade::Dig);
            // Another visit, and the pitch is anybody's again.
            w.camp.visit += 1;
            assert!(!w.gave_way(lane.n));
        }
    }

    #[test]
    fn at_night_they_sit_by_fires_that_light_the_moor() {
        let mut w = field();
        let lane = lane_with(&w, Trade::Dig);
        at(&mut w, lane.mouth.offset(0, 2), DAY_TURNS + 900);
        let fires = w.wanderers_fires();
        assert!(!fires.is_empty());
        let fire = fires
            .iter()
            .min_by_key(|f| f.0.distance(lane.mouth))
            .unwrap()
            .0;
        assert!(fire.distance(lane.mouth) <= 6);
        assert!(w.sight().brightness(fire) > 0);
        let route = w.route_of(lane.n);
        let one = w.walkers().into_iter().find(|w| w.route == route).unwrap();
        assert_eq!(one.activity, Activity::Camp);
        assert!(one.pos.is_adjacent(fire));
        at(&mut w, lane.mouth.offset(0, 2), 1200);
        assert!(w.wanderers_fires().is_empty());
    }

    #[test]
    fn every_kind_of_work_has_its_words() {
        use Activity::*;
        for does in [
            Probe, Dig, Unearth, Break, Carry, Ready, Mind, Search, Sort, Wary, Camp,
        ] {
            let work = &WORDS.work[&does];
            assert!(work.caption.contains("{name}") && work.caption.contains("{trade}"));
            assert!(!work.greet.is_empty() && work.ask.len() <= 84, "{does:?}");
        }
        assert_eq!(WORDS.work.len(), 11);
    }

    #[test]
    fn what_they_have_done_is_saved() {
        let mut w = field();
        w.wanderers.aside.insert(4, 20);
        w.wanderers.opened.insert(9, 700);
        let raw = postcard::to_allocvec(&w).unwrap();
        let back: World = postcard::from_bytes(&raw).unwrap();
        assert_eq!(back.wanderers, w.wanderers);
        assert_eq!(back.wanderers_traces(), w.wanderers_traces());
    }
}
