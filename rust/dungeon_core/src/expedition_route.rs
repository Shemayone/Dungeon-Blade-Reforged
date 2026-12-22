//! A rival can announce only a tomb it can reach from this field's trail.
//! Ignore moving actors here. The party deals with them on the journey.
use crate::geom::{Dir8, GridPos};
use crate::maze::MAZE;
use crate::tile::Tile;
use crate::world::World;
use std::collections::VecDeque;

struct Ways<'a> {
    world: &'a World,
    previous: Vec<Vec<Option<GridPos>>>,
}

impl<'a> Ways<'a> {
    fn from_trail(world: &'a World) -> Option<Self> {
        let trail = world.camp.trailhead?;
        if world.levels.len() <= MAZE || world.camp.level == Some(MAZE) {
            return None;
        }
        let mut ways = Self {
            world,
            previous: world.levels[..=MAZE]
                .iter()
                .map(|l| vec![None; l.cells.len()])
                .collect(),
        };
        let mut open = VecDeque::from([trail]);
        ways.record(trail, trail);
        while let Some(here) = open.pop_front() {
            for dir in Dir8::ALL {
                let (dx, dy) = dir.delta();
                let next = here.offset(dx, dy);
                let level = &world.levels[next.level];
                if !level.in_bounds(next.x, next.y) || ways.parent(next).is_some() {
                    continue;
                }
                if !world.is_passable(next) && world.door_to_open(next).is_none() {
                    continue;
                }
                // Stepping onto a mouth or stair commits the party to the
                // descent. Neither end is a shortcut across the corridor.
                if let Some(change) = level.tile(next.x, next.y).level_change() {
                    if change < 0 || next.level >= MAZE || here == trail {
                        continue;
                    }
                    let foot = GridPos {
                        level: next.level + 1,
                        ..next
                    };
                    if world.levels[foot.level].tile(foot.x, foot.y) != Tile::StairsUp
                        || !world.is_passable(foot)
                        || world.forbidden_threshold(next)
                        || world.forbidden_threshold(foot)
                    {
                        continue;
                    }
                    ways.record(next, here);
                    ways.record(foot, next);
                    open.push_back(foot);
                } else {
                    ways.record(next, here);
                    open.push_back(next);
                }
            }
        }
        Some(ways)
    }

    fn index(&self, at: GridPos) -> usize {
        (at.y * self.world.levels[at.level].width + at.x) as usize
    }

    fn record(&mut self, at: GridPos, from: GridPos) {
        let index = self.index(at);
        self.previous[at.level][index] = Some(from);
    }

    fn parent(&self, at: GridPos) -> Option<GridPos> {
        self.previous[at.level][self.index(at)]
    }

    fn target(&self, n: usize) -> Option<GridPos> {
        let room = self.world.rooms.get(n)?;
        if room.level as usize != MAZE {
            return None;
        }
        let (x, y, w, h) = room.rect;
        let centre = GridPos::new(MAZE, x + w / 2, y + h / 2);
        self.world
            .room_floor(n)
            .into_iter()
            .filter(|&p| self.parent(p).is_some())
            .min_by_key(|&p| centre.distance(p))
    }
}

impl World {
    /// Scripted field run. Reserve one reachable tomb and put the looter
    /// back at the signpost to watch a friendly crew take the road.
    #[doc(hidden)]
    pub fn qa_march(&mut self) -> Vec<crate::Event> {
        let mut events = Vec::new();
        if let (Some(trail), Some(&room)) =
            (self.camp.trailhead, self.reachable_raid_rooms().first())
        {
            self.player_mut().pos = trail;
            if self.expedition_gangs().next().is_none() {
                let r = self.new_rival().unwrap();
                self.raids.plans.insert(r, room);
                self.start_expeditions(&mut events);
            }
            let first = self.expedition_gangs().next();
            if let Some((g, _)) = first {
                self.gangs[g].standing = crate::faction::Standing::Friends;
                self.gangs[g].mood = Some(crate::faction::Mood::Friendly);
            }
        }
        events
    }

    pub(crate) fn reachable_raid_rooms(&self) -> Vec<usize> {
        let Some(ways) = Ways::from_trail(self) else {
            return Vec::new();
        };
        self.raid_rooms()
            .into_iter()
            .filter(|&n| ways.target(n).is_some())
            .collect()
    }

    /// Omit the signpost itself, but include both ends of each descent.
    pub(crate) fn expedition_route(&self, n: usize) -> Option<Vec<GridPos>> {
        let ways = Ways::from_trail(self)?;
        let mut at = ways.target(n)?;
        let mut steps = Vec::new();
        while Some(at) != self.camp.trailhead {
            steps.push(at);
            at = ways.parent(at)?;
        }
        steps.reverse();
        Some(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_announced_route_walks_through_both_real_stairs() {
        let w = crate::field::roll_field_for_test(7);
        let rooms = w.reachable_raid_rooms();
        assert!(!rooms.is_empty());
        let route = w.expedition_route(rooms[0]).unwrap();
        assert!(w.camp.trailhead.unwrap().is_adjacent(route[0]));
        assert!(w.room_floor(rooms[0]).contains(route.last().unwrap()));
        for pair in route.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!(w.is_passable(b) || w.door_to_open(b).is_some());
            if a.level == b.level {
                assert!(a.is_adjacent(b));
            } else {
                assert_eq!(b, GridPos::new(a.level + 1, a.x, a.y));
                assert_eq!(w.levels[a.level].tile(a.x, a.y).level_change(), Some(1));
                assert_eq!(w.levels[b.level].tile(b.x, b.y), Tile::StairsUp);
            }
        }
    }
}
