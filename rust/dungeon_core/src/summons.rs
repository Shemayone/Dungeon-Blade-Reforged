//! Short walks to speaking distance in camp. The guard and the guide
//! follow the same doors and paths without advancing the world's clock.
use crate::{GridPos, World};
use std::collections::{HashMap, VecDeque};

enum Visitor {
    Guide,
    Guard,
}

impl World {
    /// The summons is an invitation. The player can listen, leave or
    /// walk to the pavilion using the normal path and movement costs.
    pub(crate) fn guard_page(&self) -> Option<crate::dialogue::Dialogue> {
        use crate::dialogue::{Dialogue, Next, Portrait, Reply};
        if !self.guard_waiting() || self.guard_route().is_empty() {
            return None;
        }
        let t = &crate::story::words().guard;
        let line = if self.has_mask_for_buyer() {
            "mask"
        } else {
            "work"
        };
        let choice = |key: &str, next| Reply {
            words: t[key].clone(),
            next,
            check: None,
        };
        let mut replies = vec![choice("ask", Next::Follow(t["answer"].clone()))];
        let tent = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Buyer)?;
        let (x, y) = tent.outside();
        if self.route_to(x, y - 1).is_some_and(|path| !path.is_empty()) {
            replies.push(choice("go", Next::Act(crate::Action::Travel(x, y - 1))));
        }
        replies.push(choice("later", Next::Leave));
        Some(Dialogue {
            name: t["name"].clone(),
            place: t["place"].clone(),
            portrait: Portrait::Looter(Some(crate::Background::Knight)),
            line: t[line].replace("{looter}", &self.player().name),
            replies,
            detail: String::new(),
        })
    }

    pub fn guard_route(&self) -> Vec<GridPos> {
        self.visitor_route(Visitor::Guard, None)
    }

    pub fn guard_route_from(&self, from: GridPos) -> Vec<GridPos> {
        self.visitor_route(Visitor::Guard, Some(from))
    }

    pub fn guide_route(&self) -> Vec<GridPos> {
        self.visitor_route(Visitor::Guide, None)
    }

    pub fn guide_route_from(&self, from: GridPos) -> Vec<GridPos> {
        self.visitor_route(Visitor::Guide, Some(from))
    }

    /// The walk and the travelling companion yield to the same people,
    /// loose goods and usable features.
    pub(crate) fn visitor_clear(&self) -> impl Fn(GridPos) -> bool + '_ {
        let walkers = self.walkers();
        let ghost = self.whisperer_in_view();
        let fighter = self.fighter_position();
        move |p| {
            self.is_passable(p)
                && self.is_visible(p)
                && !self.covered(p)
                && self.actor_at(p).is_none()
                && ghost != Some(p)
                && fighter != Some(p)
                && !walkers.iter().any(|w| w.pos == p)
                && self
                    .current_level()
                    .cell(p.x, p.y)
                    .is_some_and(|c| !c.has_entities())
        }
    }

    /// Search outwards from the looter so the reverse walk naturally
    /// stops at the tent flap. Keep it visible even at the closest zoom.
    fn visitor_route(&self, visitor: Visitor, from: Option<GridPos>) -> Vec<GridPos> {
        let reserved = match visitor {
            Visitor::Guide if self.guide_waiting() => None,
            Visitor::Guard if self.guard_waiting() => {
                self.guide_position().or_else(|| self.radnar_at_alehouse())
            }
            _ => return Vec::new(),
        };
        let open = self.visitor_clear();
        let clear = |p| Some(p) != reserved && open(p);
        let route = self.visitor_path(self.player().pos, None, &clear);
        let (Some(from), Some(&landing)) = (from, route.last()) else {
            return route;
        };
        // Preserve the landing even when the looter turns a corner.
        if let Some(i) = route.iter().position(|&p| p == from) {
            return route[i..].to_vec();
        }
        let resumed = self.visitor_path(landing, Some(from), &clear);
        if resumed.is_empty() {
            route
        } else {
            resumed
        }
    }

    /// The initial search ends one step short of the player. A later
    /// search reaches the landing directly, allowing an extra cell around
    /// the edges for a player who has just moved and a detour around them.
    fn visitor_path(
        &self,
        destination: GridPos,
        from: Option<GridPos>,
        clear: &impl Fn(GridPos) -> bool,
    ) -> Vec<GridPos> {
        let here = self.player().pos;
        let mut queue = VecDeque::from([(destination, 0)]);
        let mut toward = HashMap::from([(destination, destination)]);
        let mut start = from.unwrap_or(destination);
        let margin = i32::from(from.is_some());
        let score = |p: GridPos| (p.distance(here), self.camp_tile(p) == Some(','));
        while let Some((at, steps)) = queue.pop_front() {
            if from == Some(at) {
                break;
            }
            if from.is_none() && score(at) > score(start) {
                start = at;
            }
            if steps == 6 + 2 * margin {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = at.offset(dx, dy);
                if (p.x - here.x).abs() <= 4 + margin
                    && (p.y - here.y).abs() <= 2 + margin
                    && !toward.contains_key(&p)
                    && self.camp_edge(at, p)
                    && clear(p)
                {
                    toward.insert(p, at);
                    queue.push_back((p, steps + 1));
                }
            }
        }
        let mut route = Vec::new();
        while start != destination {
            let Some(&next) = toward.get(&start) else {
                return Vec::new();
            };
            route.push(start);
            start = next;
        }
        if from.is_some() {
            route.push(destination);
        }
        route
    }
}
