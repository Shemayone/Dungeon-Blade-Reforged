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

    /// Two standing posts, independent of the courier who brings the
    /// summons. The flag is true for the bodyguard inside. The renderer
    /// applies visibility and roof cover, as for other people in camp.
    pub fn pavilion_guards(&self) -> Vec<(GridPos, bool)> {
        // Nobody guards an empty tent.
        if !self.at_camp() || self.patron_gone() {
            return Vec::new();
        }
        self.guard_posts(self.free_for_visitor())
    }

    pub fn pavilion_guard_at(&self, p: GridPos) -> Option<bool> {
        if Some(p.level) != self.camp.level {
            return None;
        }
        self.pavilion_guards()
            .into_iter()
            .find_map(|(at, inside)| (at == p).then_some(inside))
    }

    fn guard_posts(&self, clear: impl Fn(GridPos) -> bool) -> Vec<(GridPos, bool)> {
        let mut guards = Vec::new();
        if !self.at_camp() {
            return guards;
        }
        let Some(tent) = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Buyer)
        else {
            return guards;
        };
        let (x, y) = tent.outside();
        let door = GridPos::new(self.player().pos.level, x, y);
        // Stand beside the flap. Leave both its approach and the aisle
        // inside free even when the looter steps onto a guard's post.
        let outside = (0..=1)
            .flat_map(|dy| [-1, 1, -2, 2].map(|dx| door.offset(dx, dy)))
            .find(|&p| !self.reserved_entrance(p) && clear(p));
        if let Some(p) = outside {
            guards.push((p, false));
        }
        let inside = (tent.y..y)
            .flat_map(|row| [1, -1, 2, -2].map(|dx| door.offset(dx, row - y)))
            .find(|&p| {
                self.camp_plot(p) == Some(tent) && self.camp_tile(p) == Some('.') && clear(p)
            });
        if let Some(p) = inside {
            guards.push((p, true));
        }
        guards
    }

    /// The sentries, the walk and the travelling companion yield to the
    /// same people, loose goods and usable features.
    fn free_for_visitor(&self) -> impl Fn(GridPos) -> bool + '_ {
        let walkers = self.walkers();
        let ghost = self.whisperer_in_view();
        let fighter = self.fighter_position();
        move |p| {
            self.is_passable(p)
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

    pub(crate) fn visitor_clear(&self) -> impl Fn(GridPos) -> bool + '_ {
        let clear = self.free_for_visitor();
        let guards = self.guard_posts(&clear);
        move |p| {
            self.is_visible(p)
                && !self.covered(p)
                && clear(p)
                && !guards.iter().any(|&(at, _)| at == p)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::Next;
    use crate::{Background, Event, Interaction, InteractionTarget, ItemKind, ItemLocation};

    fn camp() -> (World, GridPos, GridPos) {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        let field = w.player().pos;
        w.region = Some(crate::region::Region::new(7));
        w.start_at_camp(30);
        let tent = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Buyer)
            .unwrap();
        let (x, y) = tent.outside();
        let door = GridPos::new(w.player().pos.level, x, y);
        stand(&mut w, door);
        (w, door, field)
    }

    fn stand(w: &mut World, at: GridPos) {
        assert!(w.is_passable(at));
        w.player_mut().pos = at;
        w.refresh_sight();
    }

    #[test]
    fn both_posts_avoid_the_door_and_yield_to_people_goods_and_the_two_approaches() {
        let (mut w, door, field) = camp();
        w.story.open = Some(1);
        let posts = w.pavilion_guards();
        assert_eq!(posts.len(), 2);
        let (outer, inner) = (posts[0].0, posts[1].0);
        assert!(w.camp_plot(outer).is_none());
        assert_eq!(
            w.camp_plot(inner).unwrap().site,
            crate::settlement::Site::Buyer
        );
        assert_ne!(outer.x, door.x);
        assert_ne!(inner.x, door.x);
        assert!(w.is_passable(outer) && w.is_passable(inner));
        assert!(w.guard_waiting() && w.guide_waiting());
        for path in [w.guard_route(), w.guide_route()] {
            assert!(!path.is_empty());
            assert!(!path.contains(&outer) && !path.contains(&inner));
        }
        assert_eq!(w.pavilion_guards(), posts);
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(outer))
            .unwrap();
        stand(&mut w, inner);
        let shifted = w.pavilion_guards();
        assert_eq!(shifted.len(), 2);
        assert!(shifted
            .iter()
            .all(|&(at, _)| at != outer && at != inner && at.x != door.x));
        stand(&mut w, field);
        assert!(w.pavilion_guards().is_empty());
    }

    #[test]
    fn a_closed_roof_hides_the_bodyguard_and_the_two_introductions_survive_reload() {
        let (mut w, door, _) = camp();
        let posts = w.pavilion_guards();
        let bodyguard = posts[1].0;
        assert!(w.covered(bodyguard) && w.default_interaction(bodyguard).is_none());
        let before = w.turn();
        for (at, inside) in posts {
            if inside {
                stand(&mut w, at.offset(0, 1));
            }
            assert_eq!(w.pavilion_guard_at(at), Some(inside));
            let talk = (InteractionTarget::Walker(at), Interaction::Talk);
            assert_eq!(w.default_interaction(at), Some(talk));
            let topic = w
                .interact(talk.0, talk.1)
                .into_iter()
                .find_map(|e| match e {
                    Event::Dialogue(t) => Some(t),
                    _ => None,
                })
                .unwrap();
            let (page, meet) = w.opening_dialogue(&topic).unwrap();
            assert_eq!(page.name, World::pavilion_guard_name(inside));
            assert!(page
                .replies
                .iter()
                .any(|r| matches!(r.next, Next::Follow(_))));
            w.perform(meet.unwrap());
            let saved = postcard::to_allocvec(&w).unwrap();
            w = postcard::from_bytes(&saved).unwrap();
            w.refresh_sight();
            let (repeat, action) = w.opening_dialogue(&topic).unwrap();
            assert!(action.is_none());
            assert_ne!(repeat.line, page.line);
            let Next::Page(question) = &repeat.replies[0].next else {
                panic!()
            };
            assert!(!w.dialogue(question).unwrap().line.is_empty());
            stand(&mut w, door.offset(0, 3));
            assert!(w.dialogue(question).is_none());
        }
        assert_eq!(w.turn(), before);
        assert!(w.meetings.met.contains("inner_guard") && w.meetings.met.contains("outer_guard"));
        assert!(!w.lore.journal.iter().any(|s| s == "guard_message"));
    }
}
