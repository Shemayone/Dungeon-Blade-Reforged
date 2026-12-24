//! The hands of the lich: one to a maze field that goes deep enough,
//! each the commander of every dead thing in its districts.
//!
//! - It commands. While it stands, the dead of its districts strike at
//!   +1, and what one of them sees the others come to look at.
//! - It is one of three: the marshal with a guard of six that holds the
//!   doors of its hall, the hierophant with its rites, the seneschal
//!   who pays the living to hunt.
//! - It spreads. At each restock, one to three quiet tombs in the
//!   districts next to its own turn restless.
//! - It returns. Destroyed, it stands again after three restocks unless
//!   the vessel that holds its name, hidden in one of its districts,
//!   has been found and broken.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::combat::Family;
use crate::entity::{ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::loot::{self, Find};
use crate::maze::MAZE;
use crate::noise::{loud, Sound};
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::Location;

/// What the dead of its districts add to their attacks while it stands.
pub const COMMAND_ATTACK: i32 = 1;
/// The lowest tier of district a hand will sit in.
pub const HAND_TIER: u8 = 4;
/// Restocks between its fall and its standing again.
pub const RETURN_AFTER: u32 = 3;
/// Quiet tombs it wakes at a restock, at the least and at the most.
pub const SPREADS: (i32, i32) = (1, 3);
/// The marshal's guard, and how many of it hold the doors.
pub const MARSHAL_GUARD: usize = 6;
pub const MARSHAL_HOLDS: usize = 2;
/// Turns between the hierophant's rites.
pub const RITE_EVERY: u64 = 3;
/// Its black fire: damage, and from how near to how far it is thrown.
pub const HAND_FIRE: i32 = 8;
pub const HAND_FIRE_REACH: (u32, u32) = (2, 8);
/// How far its word snuffs a flame.
pub const SNUFF_REACH: u32 = 8;
/// Gold crowns in the seneschal's own purse.
pub const SENESCHAL_PURSE: (i32, i32) = (20, 40);
/// Dread lifted when one is destroyed.
pub const DREAD_LIFTED: i32 = 5;
/// How far the dead of a district come to what one of them sees.
pub const COMMAND_REACH: u32 = 30;

/// Which of the three it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum HandKind {
    Marshal,
    Hierophant,
    Seneschal,
}

impl HandKind {
    pub const ALL: [HandKind; 3] = [Self::Marshal, Self::Hierophant, Self::Seneschal];

    /// Its dead, each with whether it is mailed.
    pub fn retinue(self) -> Vec<(ActorKind, bool)> {
        match self {
            HandKind::Marshal => vec![(ActorKind::BoneWalker, true); MARSHAL_GUARD],
            HandKind::Hierophant => vec![(ActorKind::BoneWalker, false); 3],
            HandKind::Seneschal => vec![
                (ActorKind::Shambler, false),
                (ActorKind::Shambler, false),
                (ActorKind::BoneWalker, true),
                (ActorKind::BoneWalker, true),
            ],
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Marshal => "the marshal",
            Self::Hierophant => "the hierophant",
            Self::Seneschal => "the seneschal",
        }
    }

    /// What it was, for one who looks at it.
    pub fn was(self) -> &'static str {
        match self {
            Self::Marshal => {
                "It was the war leader of the old kings. It still stands like one: where it can see every door."
            }
            Self::Hierophant => {
                "It was the high priest of the barrows. Its mouth moves all the time, and the flames near it lean away."
            }
            Self::Seneschal => {
                "It was the keeper of the royal hoard. It wears the keys still, and a purse that is not empty."
            }
        }
    }
}

/// One hand of the lich and what the looter has done about it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Hand {
    pub actor: ActorId,
    pub kind: HandKind,
    /// Where it stands, and stands again.
    pub home: GridPos,
    /// The district it sits in, by its place in the list.
    pub district: u8,
    /// The vessel that holds its name, and the district that hides it.
    pub vessel: Option<StructureId>,
    pub vessel_district: u8,
    /// The vessel is broken: it will not stand again.
    pub broken: bool,
    /// The count of restocks at which it was destroyed, while it lies.
    pub fallen_at: Option<u32>,
    /// Those of the marshal's guard that hold a door, and which.
    pub holders: Vec<(ActorId, GridPos)>,
    /// The turn of its next rite, and how many it has said.
    pub rite_at: u64,
    pub rites: u32,
    /// It knows the looter is in its districts.
    pub roused: bool,
}

impl Hand {
    pub fn stands(&self) -> bool {
        self.fallen_at.is_none()
    }
}

impl World {
    pub fn hands(&self) -> &[Hand] {
        &self.hands
    }

    pub(crate) fn hand_of_actor(&self, actor: ActorId) -> Option<usize> {
        self.hands.iter().position(|h| h.actor == actor)
    }

    /// The districts a hand commands: its own and those joined to it.
    fn hand_districts(&self, i: usize) -> Vec<u8> {
        let own = self.hands[i].district;
        let mut out = vec![own];
        if let Some(d) = self.districts.get(own as usize) {
            out.extend(d.links.iter().copied());
        }
        out
    }

    /// The standing hand whose districts a tile lies in.
    fn commanded_by(&self, pos: GridPos) -> Option<usize> {
        if pos.level != MAZE || self.hands.is_empty() {
            return None;
        }
        let d = (self.zone_at(pos) as usize).checked_sub(1)? as u8;
        (0..self.hands.len())
            .find(|i| self.hands[*i].stands() && self.hand_districts(*i).contains(&d))
    }

    fn is_dead_thing(kind: ActorKind) -> bool {
        kind.stats()
            .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit))
    }

    /// Whether one of the dead strikes under a hand's command.
    pub(crate) fn under_command(&self, id: ActorId) -> bool {
        let actor = self.actor(id);
        Self::is_dead_thing(actor.kind)
            && actor.kind != ActorKind::HandOfTheLich
            && self.commanded_by(actor.pos).is_some()
    }

    // ---- generation ----------------------------------------------------

    /// The rooms of a district, by their place in the record.
    fn rooms_of_district(&self, d: u8) -> Vec<usize> {
        (0..self.rooms.len())
            .filter(|n| {
                self.rooms[*n].level as usize == MAZE && self.rooms[*n].zone == d as u16 + 1
            })
            .collect()
    }

    /// Plain wall between the hall about `home` and a corridor, where
    /// another way in could be broken: which of `floor` is just inside it,
    /// and the wall itself.
    fn breach_for(&self, home: GridPos, floor: &[GridPos]) -> Option<(usize, GridPos)> {
        let open = |p: GridPos| self.levels[p.level].tile(p.x, p.y).is_walkable();
        let bare = |p: GridPos| {
            self.levels[p.level]
                .cell(p.x, p.y)
                .is_some_and(|c| c.structures.is_empty())
        };
        floor.iter().enumerate().find_map(|(i, p)| {
            let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .find(|&(dx, dy)| {
                    let wall = p.offset(dx, dy);
                    let beyond = wall.offset(dx, dy);
                    let sides = [wall.offset(dy, dx), wall.offset(-dy, -dx)];
                    matches!(self.levels[wall.level].tile(wall.x, wall.y), Tile::Wall(_))
                        && bare(wall)
                        && open(beyond)
                        && bare(beyond)
                        && self.zone_at(beyond) == self.zone_at(*p)
                        && !self.rooms.iter().any(|r| r.holds(beyond))
                        && sides.into_iter().all(|s| !open(s))
                })?;
            (p.distance(home) <= 6).then(|| (i, p.offset(dx, dy)))
        })
    }

    /// Sets a hand of the lich in the deepest district of a field whose
    /// maze reaches the fourth tier, with its guard and its vessel. The
    /// region names which of the three it is, so that each is met once.
    pub(crate) fn found_hands(&mut self, settled: Option<HandKind>) {
        if !self.hands.is_empty() {
            return;
        }
        let Some(d) = (0..self.districts.len())
            .filter(|d| self.districts[*d].tier >= HAND_TIER)
            .max_by_key(|d| (self.districts[*d].tier, self.districts[*d].steps, *d))
        else {
            return;
        };
        let d = d as u8;
        // The roll is made either way, so that what is made after it is
        // the same whoever settled the kind.
        let rolled = self.rng.choose(&HandKind::ALL);
        let kind = settled.unwrap_or(rolled);
        let retinue = kind.retinue();
        // The largest unclaimed lair with room for its retinue. The
        // marshal needs two usable thresholds with a free guard square
        // just inside each one, even if that means taking another hall.
        let rooms = self.rooms_of_district(d);
        let lorded = |w: &World, n: usize| {
            w.actors().any(|(_, a)| {
                a.kind == ActorKind::BarrowLord && a.pos.level == MAZE && w.rooms[n].holds(a.pos)
            })
        };
        let area = |w: &World, n: usize| w.rooms[n].rect.2 * w.rooms[n].rect.3;
        let Some((hall, home, floor, doors, broken)) = rooms
            .iter()
            .copied()
            .filter(|n| !lorded(self, *n))
            .filter_map(|n| {
                let (x, y, w, h) = self.rooms[n].rect;
                let centre = GridPos::new(MAZE, x + w / 2, y + h / 2);
                let exits = self.doorways(centre);
                let mut floor = self.room_floor(n);
                floor.retain(|p| self.creature_can_enter(*p) && !exits.contains(p));
                floor
                    .sort_by_key(|p| ((p.x - centre.x).pow(2) + (p.y - centre.y).pow(2), p.y, p.x));
                let home = *floor.first()?;
                floor.remove(0);
                let mut doors = Vec::new();
                if kind == HandKind::Marshal {
                    for door in exits {
                        if !self.creature_can_enter(door) {
                            continue;
                        }
                        let guard = floor
                            .iter()
                            .enumerate()
                            .skip(doors.len())
                            .find(|(_, p)| p.is_adjacent(door) && p.distance(home) <= 6);
                        if let Some((i, _)) = guard {
                            floor.swap(i, doors.len());
                            doors.push(door);
                            if doors.len() == MARSHAL_HOLDS {
                                break;
                            }
                        }
                    }
                }
                // In a district of closed rooms the marshal has had another
                // way broken through to the corridor, for its second post.
                let mut broken = None;
                if kind == HandKind::Marshal && doors.len() + 1 == MARSHAL_HOLDS {
                    broken = self.breach_for(home, &floor[doors.len()..]);
                    if let Some((i, door)) = broken {
                        floor.swap(doors.len() + i, doors.len());
                        doors.push(door);
                    }
                }
                Some((n, home, floor, doors, broken.map(|b| b.1)))
            })
            .max_by_key(|(n, home, floor, doors, broken)| {
                (
                    floor.iter().filter(|p| p.distance(*home) <= 6).count() >= retinue.len(),
                    doors.len(),
                    broken.is_none(),
                    self.rooms[*n].lair,
                    area(self, *n),
                    *n,
                )
            })
        else {
            return;
        };
        if let Some(door) = broken {
            let zone = self.zone_at(home);
            self.levels[door.level].set_tile(door.x, door.y, Tile::Doorway);
            self.levels[door.level].set_zone(door.x, door.y, zone);
        }
        let Some(actor) = self.spawn_actor(ActorKind::HandOfTheLich, home) else {
            return;
        };
        let mut hand = Hand {
            actor,
            kind,
            home,
            district: d,
            vessel: None,
            vessel_district: d,
            broken: false,
            fallen_at: None,
            holders: Vec::new(),
            rite_at: 0,
            rites: 0,
            roused: false,
        };

        // The door-holders, then the rest of the retinue near the seat.
        for (i, ((what, mailed), post)) in retinue.into_iter().zip(floor).enumerate() {
            let Some(id) = self.spawn_actor(what, post) else {
                break;
            };
            if mailed {
                self.actors[id.0 as usize].extra_hits = crate::lord::MAIL_HITS;
            }
            if let Some(&door) = doors.get(i) {
                hand.holders.push((id, door));
            }
        }

        // The vessel: in a room of its districts that is not its own,
        // behind a wall, a grate or a hidden door where there is one,
        // and under a flagstone in any case.
        let mut districts = vec![d];
        districts.extend(self.districts[d as usize].links.iter().copied());
        let mut rooms: Vec<(bool, usize, u8)> = Vec::new();
        for district in districts {
            for n in self.rooms_of_district(district) {
                if n == hall || self.room_floor(n).is_empty() {
                    continue;
                }
                let room = &self.rooms[n];
                let shut = self.structures().any(|(_, s)| {
                    !s.gone
                        && s.pos.level == MAZE
                        && room.holds(s.pos)
                        && matches!(
                            s.kind,
                            StructureKind::BrickedWall
                                | StructureKind::SecretDoor
                                | StructureKind::Portcullis
                        )
                });
                rooms.push((shut, n, district));
            }
        }
        let behind: Vec<(bool, usize, u8)> = rooms.iter().copied().filter(|r| r.0).collect();
        let pool = if behind.is_empty() { &rooms } else { &behind };
        if !pool.is_empty() {
            let (_, n, district) = self.rng.choose(pool);
            let floor = self.room_floor(n);
            let at = self.rng.choose(&floor);
            let vessel = self.spawn_structure(StructureKind::Phylactery, at);
            self.structures[vessel.0 as usize].hidden = true;
            hand.vessel = Some(vessel);
            hand.vessel_district = district;
        }
        self.hands.push(hand);
    }

    // ---- command -------------------------------------------------------

    /// After every action: what one of the dead of a hand's districts
    /// sees, the others come to look at, and the hand knows.
    pub(crate) fn hand_settle(&mut self, events: &mut Vec<Event>) {
        let player = self.player().pos;
        let Some(i) = self.commanded_by(player) else {
            return;
        };
        let sees = (0..self.actors.len()).any(|n| {
            let id = ActorId(n as u32);
            let a = &self.actors[n];
            a.alive
                && !a.parked
                && id != ActorId::PLAYER
                && a.pos.level == player.level
                && a.mind.state == State::Hunting
                && Self::is_dead_thing(a.kind)
                && self.commanded_by(a.pos) == Some(i)
                && self.creature_sees_player(id)
        });
        if !sees {
            return;
        }
        let hand = self.hands[i].actor;
        let marshal = self.hands[i].kind == HandKind::Marshal;
        // The marshal's order reaches every one of its dead, however far,
        // and sends half of them round to the way behind the looter.
        let behind = if marshal {
            self.way_behind(i, player)
        } else {
            None
        };
        let holders: Vec<ActorId> = self.hands[i].holders.iter().map(|(a, _)| *a).collect();
        let mut flanking = false;
        for n in 0..self.actors.len() {
            let id = ActorId(n as u32);
            let a = &self.actors[n];
            if !a.alive
                || id == ActorId::PLAYER
                || a.pos.level != player.level
                || !Self::is_dead_thing(a.kind)
                || !matches!(
                    a.mind.state,
                    State::Idle | State::Patrolling | State::Returning | State::Investigating
                )
                || (!marshal && id != hand && a.pos.distance(player) > COMMAND_REACH)
                || self.commanded_by(a.pos) != Some(i)
            {
                continue;
            }
            let to = match behind {
                Some(back) if id != hand && !holders.contains(&id) && n % 2 == 1 => {
                    flanking = true;
                    back
                }
                _ => player,
            };
            let mind = &mut self.actors[n].mind;
            if mind.state == State::Investigating && mind.last_known == Some(to) {
                continue;
            }
            mind.state = State::Investigating;
            mind.last_known = Some(to);
            mind.arrived_at = None;
            mind.heard = mind.heard.max(1);
        }
        if !self.hands[i].roused {
            self.hands[i].roused = true;
            events.push(Event::Message(
                "A cold attention settles on you. What one of the dead here sees, all of them know, and so does what commands them."
                    .into(),
            ));
            if flanking {
                events.push(Event::Message(
                    "Somewhere off in the dark a voice like a dropped shield barks one word, and feet go two ways at once.".into(),
                ));
            }
        }
        if self.hands[i].kind == HandKind::Seneschal {
            self.seneschal_pays(events);
        }
    }

    /// The way into the looter's room that lies furthest from the
    /// marshal: where it sends the ones that go round. None when the room
    /// has one way in.
    fn way_behind(&self, i: usize, player: GridPos) -> Option<GridPos> {
        let from = self.actor(self.hands[i].actor).pos;
        let mut doors = self.doorways(player);
        if doors.len() < 2 {
            return None;
        }
        let far = |d: &GridPos| (d.x - from.x).pow(2) + (d.y - from.y).pow(2);
        doors.sort_by_key(|d| (std::cmp::Reverse(far(d)), d.y, d.x));
        doors.first().copied().filter(|d| *d != player)
    }

    /// The seneschal's gold, while it knows the looter is in its halls:
    /// every gang of the living on the level that is not the looter's
    /// friend is at war with them from now on, those who come down later
    /// as well. The cult cells take its coin too, unless the looter is
    /// kin to the sorceress, and the cult thinks the less of them for it.
    fn seneschal_pays(&mut self, events: &mut Vec<Event>) {
        use crate::faction::{Band, Standing};
        let level = self.player().pos.level;
        let kin = self.kin_to_her();
        let mut paid = 0;
        let mut cult = false;
        for g in 0..self.gangs.len() {
            let here = self.gangs[g]
                .members
                .iter()
                .any(|m| self.actor(*m).alive && self.actor(*m).pos.level == level);
            let band = self.gangs[g].band;
            if !here
                || (band == Band::Cult && kin)
                || matches!(
                    self.gangs[g].standing,
                    Standing::Friends | Standing::Foes | Standing::Routed
                )
            {
                continue;
            }
            self.gangs[g].standing = Standing::Foes;
            paid += 1;
            cult |= band == Band::Cult;
        }
        if cult {
            let standing = self.cult_standing() - 1;
            self.set_cult_standing(standing);
        }
        if paid > 0 {
            events.push(Event::Message(
                "Somewhere in the dark, coin is counted out onto stone. The living down here have been paid for you."
                    .into(),
            ));
        }
    }

    // ---- its turn ------------------------------------------------------

    /// The turn of a hand, or of one of the marshal's guard that holds
    /// a door. `None` leaves the turn to the common rules.
    pub(crate) fn hand_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.hands.is_empty() {
            return None;
        }
        let player = self.player().pos;
        // A door-holder goes to its door and stays in it.
        if let Some((i, post)) = self.hands.iter().enumerate().find_map(|(i, h)| {
            h.holders
                .iter()
                .find(|(a, _)| *a == id)
                .map(|(_, post)| (i, *post))
        }) {
            if !self.hands[i].stands() || self.actor(id).mind.state != State::Hunting {
                return None;
            }
            let here = self.actor(id).pos;
            if here.is_adjacent(player) {
                return None;
            }
            if here == post {
                return Some(cost::WAIT);
            }
            return self.step_toward(id, post, events).or(Some(cost::WAIT));
        }
        if self.actor(id).kind != ActorKind::HandOfTheLich {
            return None;
        }
        let i = self.hand_of_actor(id)?;
        if self.hands[i].kind != HandKind::Hierophant || self.actor(id).mind.state != State::Hunting
        {
            return None;
        }
        let here = self.actor(id).pos;
        if here.level != player.level || self.turn() < self.hands[i].rite_at {
            return None;
        }
        let far = here.distance(player);
        let sees = self.creature_sees_player(id);
        let seen = self.is_visible(here);
        // Its rites in turn: the light, the fallen, the fire.
        for step in 0..3 {
            let rite = (self.hands[i].rites + step) % 3;
            let done = match rite {
                0 => {
                    let lit = self.lights_near(player, 0);
                    if sees && far <= SNUFF_REACH && !lit.is_empty() {
                        if seen {
                            events.push(Event::Message(
                                "The hierophant says one word, and it is the word for dark.".into(),
                            ));
                        }
                        self.snuff_near(player, events);
                        true
                    } else {
                        false
                    }
                }
                1 => match self.body_near(here) {
                    Some(body) if far > 1 => {
                        let at = self.structure(body).pos;
                        if let Some(c) = self.structure(body).container {
                            for (item, _, _) in self.container(c).items() {
                                self.detach(item);
                                self.reattach(item, ItemLocation::Ground(at), None);
                            }
                        }
                        self.remove_structure(body);
                        if let Some(risen) = self.spawn_actor(ActorKind::BoneWalker, at) {
                            self.actors[risen.0 as usize].revealed = true;
                            self.start_hunting(risen, false, events);
                        }
                        if self.is_visible(at) {
                            events.push(Event::Message(
                                "The hierophant lifts a hand, and what lay on the floor gets up to follow it."
                                    .into(),
                            ));
                        }
                        true
                    }
                    _ => false,
                },
                _ => {
                    if sees && (HAND_FIRE_REACH.0..=HAND_FIRE_REACH.1).contains(&far) {
                        events.push(Event::Message(
                            "Black fire runs across the floor from the hierophant's hand and climbs you."
                                .into(),
                        ));
                        self.last_harm = "the hierophant's black fire".to_string();
                        self.hurt_player(
                            HAND_FIRE,
                            Location::Body,
                            ActorKind::HandOfTheLich,
                            events,
                        );
                        true
                    } else {
                        false
                    }
                }
            };
            if done {
                self.hands[i].rites = rite + 1;
                self.hands[i].rite_at = self.turn() + RITE_EVERY;
                self.make_noise(here, loud::FIGHT, Sound::Swing, id, false, events);
                return Some(cost::WAIT);
            }
        }
        None
    }

    // ---- its fall, and what comes after --------------------------------

    /// What a look at a hand tells.
    pub(crate) fn hand_known(&self, actor: ActorId) -> Option<String> {
        let h = &self.hands[self.hand_of_actor(actor)?];
        Some(format!(
            "This is {}, a hand of the lich. {}",
            h.kind.title(),
            h.kind.was()
        ))
    }

    /// A hand is destroyed: what it wore lies where it fell, the dread
    /// of the place lifts, and unless its vessel is broken it will be
    /// back.
    pub(crate) fn hand_falls(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let Some(i) = self.hand_of_actor(id) else {
            return;
        };
        if !self.hands[i].stands() {
            return;
        }
        self.hands[i].fallen_at = Some(self.restocks);
        self.hands[i].roused = false;
        let at = self.actor(id).pos;
        let tier = self
            .district_at(at)
            .map_or(HAND_TIER, |d| d.tier)
            .clamp(1, 5);
        let burial = loot::Burial::new(loot::Rank::Royal, tier, loot::TombState::SealedDry);
        let piece = loot::notable(&mut self.play_rng, burial);
        if let Some(item) = self.put(piece, ItemLocation::Ground(at)) {
            self.note_origin(item, at);
        }
        if self.hands[i].kind == HandKind::Seneschal {
            let crowns = self.play_rng.range(SENESCHAL_PURSE.0, SENESCHAL_PURSE.1) as u32;
            let purse = Find {
                count: crowns,
                make: Some(crate::entity::Make::Gold),
                ..Find::plain(ItemKind::Coins)
            };
            self.put(purse, ItemLocation::Ground(at));
        }
        let title = self.hands[i].kind.title();
        let mut line = format!(
            "The hand of the lich comes apart where it stands, and for a moment {title} is only old bone and older cloth."
        );
        if self.hands[i].broken {
            line += " Nothing holds its name any more. It will not stand again.";
        } else if !self.wound_stays_open(id) {
            let place = self
                .districts
                .get(self.hands[i].vessel_district as usize)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "these halls".to_string());
            line += &format!(
                " The pieces are already turning toward each other. Its name is kept somewhere it is not: in a vessel under the floor, in {place}. Until that is broken it will be back."
            );
        }
        events.push(Event::Message(line));
        self.village_hears(crate::jobs::News::Hand, events);
        self.hand_gives_piece(i, events);
        self.spread_stops(self.hands[i].kind, events);
        let p = self.player_mut();
        let lifted = DREAD_LIFTED.min(p.dread.max(0));
        p.dread -= lifted;
        if lifted > 0 {
            events.push(Event::Message(format!(
                "The cold attention is gone from the air. Your dread is {lifted} the less."
            )));
        }
    }

    /// The looter lifts the vessel that holds a hand's name whole, for the
    /// sorceress. The name is out of the field: the hand that falls stays
    /// down, as if the jar were broken.
    pub(crate) fn lift_vessel(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let at = st.pos;
        if st.kind != StructureKind::Phylactery
            || st.gone
            || st.hidden
            || !self.player().pos.is_adjacent(at)
            || !self.may_lift_vessel()
        {
            events.push(Event::Message("You can't lift that.".into()));
            return cost::FREE;
        }
        self.remove_structure(id);
        let mut find = crate::loot::Find::plain(ItemKind::BlackJar);
        find.count = 1;
        let jar = self.hand(find, events);
        if let Some(jar) = jar {
            self.items[jar.0 as usize].errand =
                crate::story::errand_wanting(crate::story::Want::Jar);
        }
        let Some(i) = self.hands.iter().position(|h| h.vessel == Some(id)) else {
            events.push(Event::Message(
                "You lift the black jar out of its hollow. It is lighter than it should be.".into(),
            ));
            return cost::STEP * 3;
        };
        self.hands[i].broken = true;
        self.hands[i].vessel = None;
        let title = self.hands[i].kind.title();
        events.push(Event::Message(format!(
            "You lift the black jar out of its hollow, whole. It is cold through your gloves, and it is heavier on one side than the other, as if something inside has turned to look at you. Without it, {title} cannot stand again once it falls."
        )));
        cost::STEP * 3
    }

    /// Whether the sorceress has asked for a black jar, whole.
    pub(crate) fn may_lift_vessel(&self) -> bool {
        self.story.open.is_some()
            && self.story.open == crate::story::errand_wanting(crate::story::Want::Jar)
    }

    /// The looter breaks the vessel that holds a hand's name.
    pub(crate) fn break_vessel(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let at = st.pos;
        if st.kind != StructureKind::Phylactery
            || st.gone
            || st.hidden
            || !self.player().pos.is_adjacent(at)
        {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        self.remove_structure(id);
        self.make_noise(
            at,
            loud::FIGHT,
            Sound::Swing,
            ActorId::PLAYER,
            false,
            events,
        );
        let Some(i) = self.hands.iter().position(|h| h.vessel == Some(id)) else {
            events.push(Event::Message(
                "The jar breaks. There is nothing in it but dust.".into(),
            ));
            return cost::STEP;
        };
        self.hands[i].broken = true;
        self.hands[i].vessel = None;
        let title = self.hands[i].kind.title();
        if self.hands[i].stands() {
            // It knows, and it comes.
            let actor = self.hands[i].actor;
            let player = self.player().pos;
            let mind = &mut self.actors[actor.0 as usize].mind;
            if mind.state != State::Hunting {
                mind.state = State::Investigating;
                mind.last_known = Some(player);
                mind.arrived_at = None;
            }
            events.push(Event::Message(format!(
                "The black jar breaks, and a name goes out of it like breath on a cold day. Far off, {title} has felt it. Destroyed now, it stays destroyed."
            )));
        } else {
            events.push(Event::Message(format!(
                "The black jar breaks, and a name goes out of it like breath on a cold day. The pieces of {title} will lie where they fell."
            )));
        }
        cost::STEP
    }

    /// The field has had its days: a standing hand wakes quiet tombs in
    /// the districts next to its own, and a fallen one whose vessel is
    /// whole stands again after three restocks. Returns how many rose.
    pub(crate) fn hands_restock(&mut self, events: &mut Vec<Event>) -> u32 {
        let mut risen = 0;
        for i in 0..self.hands.len() {
            if let Some(fell) = self.hands[i].fallen_at {
                if self.hands[i].broken
                    || self.wound_stays_open(self.hands[i].actor)
                    || self.restocks < fell + RETURN_AFTER
                {
                    continue;
                }
                let home = self.hands[i].home;
                let spot = if self.creature_can_enter(home) {
                    Some(home)
                } else {
                    crate::field::free_beside(self, home)
                };
                if let Some(actor) =
                    spot.and_then(|p| self.spawn_actor(ActorKind::HandOfTheLich, p))
                {
                    self.hands[i].actor = actor;
                    self.hands[i].fallen_at = None;
                    self.hands[i].rite_at = 0;
                    events.push(Event::Message(format!(
                        "The diggers who went deepest came back white. They say {} is on its feet again, and the dead below are in ranks.",
                        self.hands[i].kind.title()
                    )));
                }
                continue;
            }
            // Its neighbours' quiet tombs.
            let own = self.hands[i].district;
            let near: Vec<u8> = self
                .districts
                .get(own as usize)
                .map(|d| d.links.clone())
                .unwrap_or_default();
            let mut quiet: Vec<(u32, StructureId)> = self
                .structures()
                .filter(|(_, s)| {
                    !s.gone
                        && !s.hidden
                        && s.pos.level == MAZE
                        && s.state == OpenState::Closed
                        && s.burial.is_some()
                })
                .filter(|(_, s)| {
                    (self.zone_at(s.pos) as usize)
                        .checked_sub(1)
                        .is_some_and(|d| near.contains(&(d as u8)))
                })
                .filter(|(_, s)| {
                    !self.actors().any(|(a, actor)| {
                        actor.alive
                            && a != ActorId::PLAYER
                            && actor.pos.level == MAZE
                            && actor.pos.distance(s.pos) <= 3
                    })
                })
                .map(|(id, _)| (0, id))
                .collect();
            for row in &mut quiet {
                row.0 = self.play_rng.below_incl(9999);
            }
            quiet.sort();
            let wake = self.play_rng.range(SPREADS.0, SPREADS.1) as usize;
            for (_, tomb) in quiet.into_iter().take(wake) {
                let at = self.structure(tomb).pos;
                let kind = if self.play_rng.percent(60) {
                    ActorKind::BoneWalker
                } else {
                    ActorKind::Shambler
                };
                if let Some(post) = crate::field::free_beside(self, at) {
                    if self.spawn_actor(kind, post).is_some() {
                        risen += 1;
                    }
                }
            }
        }
        risen
    }

    // ---- for the test scripts ------------------------------------------

    /// How the field's hand stands.
    pub fn hand_line(&self) -> String {
        let Some(h) = self.hands.first() else {
            return "no hand".to_string();
        };
        let guard = self
            .actors()
            .filter(|(id, a)| {
                a.alive
                    && *id != h.actor
                    && *id != ActorId::PLAYER
                    && a.pos.level == h.home.level
                    && a.pos.distance(h.home) <= 8
                    && Self::is_dead_thing(a.kind)
            })
            .count();
        format!(
            "{} stands {} roused {} broken {} vessel {} guard {} holders {}",
            h.kind.title(),
            h.stands(),
            h.roused,
            h.broken,
            h.vessel.is_some(),
            guard,
            h.holders.len()
        )
    }

    /// A place to stand four or so tiles from the hand, in its sight.
    pub fn hand_threshold(&self) -> Option<GridPos> {
        let h = self.hands.first()?;
        let home = self.actor(h.actor).pos;
        let mut best: Option<(u32, GridPos)> = None;
        for dy in -6..=6 {
            for dx in -6..=6 {
                let p = home.offset(dx, dy);
                let d = p.distance(home);
                if (3..=5).contains(&d)
                    && self.creature_can_enter(p)
                    && matches!(
                        self.levels[p.level].tile(p.x, p.y),
                        Tile::StoneFloor { .. } | Tile::EarthFloor
                    )
                    && self.in_plain_view(home, p)
                    && best.is_none_or(|(b, _)| d > b)
                {
                    best = Some((d, p));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// The vessel and a place to stand beside it.
    pub fn hand_vessel(&self) -> Option<(StructureId, GridPos)> {
        let vessel = self.hands.first()?.vessel?;
        let at = self.structure(vessel).pos;
        crate::field::free_beside(self, at).map(|p| (vessel, p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::field::FieldParams;
    use crate::world::{Interaction, InteractionTarget};

    /// A far field. The Tithe Gate is said to lie in another field of the
    /// region, so the hand's jar is hidden in a room of its own.
    fn far(seed: u64) -> World {
        let params = FieldParams {
            profile: "maze_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: vec!["tithe_gate".to_string()],
            hand: None,
            ..Default::default()
        };
        let mut w = crate::field::roll(seed, &params);
        w.no_wandering = true;
        w
    }

    /// A far field whose hand is of the kind asked for.
    fn with(kind: HandKind) -> World {
        (7..40)
            .map(far)
            .find(|w| w.hands().first().is_some_and(|h| h.kind == kind))
            .expect("a field with that hand")
    }

    fn stand(w: &mut World, at: GridPos) {
        w.player_mut().pos = at;
        w.player_mut().dread = 0;
        w.refresh_sight();
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    #[test]
    fn a_deep_field_has_one_hand_and_a_near_one_none() {
        let near = World::new_game(7, "Ansa", Background::Thief.character(), None);
        assert!(near.hands().is_empty());
        let w = far(7);
        assert_eq!(w.hands().len(), 1);
        let h = &w.hands()[0];
        let district = &w.districts[h.district as usize];
        assert!(district.tier >= HAND_TIER);
        assert!(w.districts.iter().all(|d| d.tier <= district.tier));
        assert_eq!(w.actor(h.actor).kind, ActorKind::HandOfTheLich);
        assert_eq!(w.actor(h.actor).pos, h.home);
        assert_eq!(w.zone_at(h.home), h.district as u16 + 1);
        // No other of its kind anywhere.
        let hands = w
            .actors()
            .filter(|(_, a)| a.kind == ActorKind::HandOfTheLich)
            .count();
        assert_eq!(hands, 1);
        // Its vessel lies hidden in one of its districts, not in its hall.
        let vessel = w.structure(h.vessel.expect("a vessel"));
        assert!(vessel.hidden);
        assert_eq!(vessel.kind, StructureKind::Phylactery);
        assert!(w.hand_districts(0).contains(&h.vessel_district));
        assert_eq!(w.zone_at(vessel.pos), h.vessel_district as u16 + 1);
        assert!(vessel.pos.distance(h.home) > 3);
    }

    #[test]
    fn each_of_the_three_has_its_own_retinue() {
        let count = |w: &World, kind: ActorKind| {
            let home = w.hands()[0].home;
            w.actors()
                .filter(|(_, a)| a.kind == kind && a.pos.level == MAZE && a.pos.distance(home) <= 6)
                .count()
        };
        let marshal = with(HandKind::Marshal);
        assert!(count(&marshal, ActorKind::BoneWalker) >= MARSHAL_GUARD);
        assert_eq!(marshal.hands()[0].holders.len(), MARSHAL_HOLDS);
        let seneschal = with(HandKind::Seneschal);
        assert!(count(&seneschal, ActorKind::Shambler) >= 2);
        assert!(seneschal.hands()[0].holders.is_empty());
        let hierophant = with(HandKind::Hierophant);
        assert!(count(&hierophant, ActorKind::BoneWalker) >= 3);
    }

    #[test]
    fn the_dead_of_its_districts_strike_at_one_better_while_it_stands() {
        let mut w = far(7);
        let home = w.hands()[0].home;
        let (walker, at) = w
            .actors()
            .filter(|(_, a)| a.kind == ActorKind::BoneWalker && a.pos.level == MAZE)
            .map(|(id, a)| (id, a.pos))
            .min_by_key(|(_, p)| p.distance(home))
            .unwrap();
        assert!(w.under_command(walker));
        let beside = crate::field::free_beside(&w, at).unwrap();
        stand(&mut w, beside);
        // A free strike is always a plain one, never a heavy move drawn back.
        let mut events = Vec::new();
        w.creature_attack(walker, true, &mut events);
        let commanded = |events: &[Event]| {
            events.iter().any(|e| {
                matches!(e, Event::Attack(roll)
                    if roll.parts.iter().any(|m| m.label == "the hand's command" && m.value == 1))
            })
        };
        assert!(commanded(&events));
        // With the hand down the dead are on their own again.
        w.hands[0].fallen_at = Some(0);
        assert!(!w.under_command(walker));
        let mut events = Vec::new();
        w.creature_attack(walker, true, &mut events);
        assert!(!commanded(&events));
    }

    #[test]
    fn what_one_of_them_sees_the_rest_come_to() {
        let mut w = far(7);
        let h = w.hands()[0].clone();
        let at = w.hand_threshold().expect("a place in its sight");
        stand(&mut w, at);
        let near: Vec<ActorId> = w
            .actors()
            .filter(|(id, a)| {
                *id != h.actor
                    && a.pos.level == MAZE
                    && a.pos.distance(h.home) <= 6
                    && World::is_dead_thing(a.kind)
            })
            .map(|(id, _)| id)
            .collect();
        assert!(!near.is_empty());
        let mut events = Vec::new();
        // Nobody has seen anything yet.
        w.hand_settle(&mut events);
        assert!(!w.hands()[0].roused);
        w.start_hunting(h.actor, false, &mut events);
        w.hand_settle(&mut events);
        assert!(w.hands()[0].roused);
        assert!(messages(&events).contains("cold attention"));
        for id in near {
            let mind = &w.actor(id).mind;
            assert!(
                matches!(
                    mind.state,
                    State::Investigating | State::Hunting | State::Dormant
                ),
                "{:?}",
                mind.state
            );
        }
    }

    #[test]
    fn the_hierophant_says_its_rites_in_turn() {
        let mut w = with(HandKind::Hierophant);
        let h = w.hands()[0].clone();
        let at = w.hand_threshold().expect("a place in its sight");
        stand(&mut w, at);
        // A torch in hand, burning.
        if let Some((item, what)) = w.light_command() {
            w.perform(Action::Interact(InteractionTarget::Item(item), what));
        }
        stand(&mut w, at);
        let hand_at = w.actor(h.actor).pos;
        // The perform may have moved things: set the hand back on its seat.
        assert!(hand_at.distance(at) <= 6);
        let mut events = Vec::new();
        w.start_hunting(h.actor, false, &mut events);
        let lit = |w: &World| w.carried_items().into_iter().any(|i| w.item(i).lit);
        let had_light = lit(&w);
        let mut said = String::new();
        for _ in 0..3 {
            let mut events = Vec::new();
            w.hands[0].rite_at = 0;
            w.hand_turn(h.actor, &mut events);
            said += &messages(&events);
            said += " | ";
        }
        if had_light {
            assert!(said.contains("the word for dark"), "{said}");
            assert!(!lit(&w));
        }
        assert!(said.contains("Black fire"), "{said}");
        // Not again until its time comes round.
        let mut events = Vec::new();
        assert_eq!(w.hand_turn(h.actor, &mut events), None);
    }

    #[test]
    fn the_marshals_door_holders_go_to_their_doors_and_stay() {
        let mut w = with(HandKind::Marshal);
        let h = w.hands()[0].clone();
        let (holder, post) = h.holders[0];
        let at = w.hand_threshold().expect("a place in its sight");
        stand(&mut w, at);
        let mut events = Vec::new();
        // At rest it is left to the common rules.
        assert_eq!(w.hand_turn(holder, &mut events), None);
        w.start_hunting(holder, false, &mut events);
        for _ in 0..40 {
            if w.actor(holder).pos == post || w.actor(holder).pos.is_adjacent(w.player().pos) {
                break;
            }
            assert!(w.hand_turn(holder, &mut events).is_some());
        }
        let there = w.actor(holder).pos;
        assert!(there == post || there.is_adjacent(w.player().pos));
        if there == post && !there.is_adjacent(w.player().pos) {
            assert_eq!(w.hand_turn(holder, &mut events), Some(cost::WAIT));
            assert_eq!(w.actor(holder).pos, post);
        }
    }

    #[test]
    fn the_marshal_sends_half_its_dead_round_to_the_way_behind() {
        let (mut w, at, back) = (7..60)
            .map(far)
            .filter(|w| {
                w.hands()
                    .first()
                    .is_some_and(|h| h.kind == HandKind::Marshal)
            })
            .find_map(|w| {
                let at = w.hand_threshold()?;
                let back = w.way_behind(0, at)?;
                Some((w, at, back))
            })
            .expect("a marshal's hall with two ways in");
        let h = w.hands()[0].clone();
        stand(&mut w, at);
        // One of its dead far off in its districts, out of the reach of
        // what the others see.
        let far_off = w
            .actors()
            .filter(|(id, a)| {
                *id != h.actor
                    && a.alive
                    && a.pos.level == MAZE
                    && a.pos.distance(at) > COMMAND_REACH
                    && World::is_dead_thing(a.kind)
                    && w.commanded_by(a.pos) == Some(0)
                    && a.mind.state == State::Idle
            })
            .map(|(id, _)| id)
            .next();
        let mut events = Vec::new();
        w.start_hunting(h.actor, false, &mut events);
        w.hand_settle(&mut events);
        let to = |w: &World, p: GridPos| {
            w.actors()
                .filter(|(id, a)| *id != h.actor && a.alive && a.mind.last_known == Some(p))
                .count()
        };
        assert!(to(&w, back) > 0, "some go round");
        assert!(to(&w, at) > 0, "some come straight on");
        assert!(messages(&events).contains("two ways at once"));
        if let Some(id) = far_off {
            assert_eq!(
                w.actor(id).mind.state,
                State::Investigating,
                "its word reaches them all"
            );
        }
    }

    #[test]
    fn the_seneschal_buys_the_cult_cells_too_unless_the_looter_is_her_kin() {
        let run = |kin: bool| {
            let mut w = with(HandKind::Seneschal);
            if kin {
                w.region = Some(crate::region::Region::new(7));
                w.story.strength = crate::story::rules().kin_after;
            }
            let h = w.hands()[0].clone();
            let at = w.hand_threshold().expect("a place in its sight");
            stand(&mut w, at);
            let spot = crate::field::free_beside(&w, at).unwrap();
            let g = w.spawn_cult(spot, 2).expect("a cell");
            let before = w.cult_standing();
            let mut events = Vec::new();
            w.start_hunting(h.actor, false, &mut events);
            w.hand_settle(&mut events);
            (w.gangs[g].standing, w.cult_standing() - before)
        };
        assert_eq!(run(false), (crate::faction::Standing::Foes, -1));
        let (standing, fell) = run(true);
        assert_ne!(standing, crate::faction::Standing::Foes);
        assert_eq!(fell, 0);
    }

    #[test]
    fn the_seneschal_pays_the_living_and_carries_a_purse() {
        let mut w = with(HandKind::Seneschal);
        let h = w.hands()[0].clone();
        let at = w.hand_threshold().expect("a place in its sight");
        stand(&mut w, at);
        let unpaid = w
            .gangs
            .iter()
            .filter(|g| {
                g.standing != crate::faction::Standing::Foes
                    && g.standing != crate::faction::Standing::Friends
                    && g.members
                        .iter()
                        .any(|m| w.actor(*m).alive && w.actor(*m).pos.level == MAZE)
            })
            .count();
        let mut events = Vec::new();
        w.start_hunting(h.actor, false, &mut events);
        w.hand_settle(&mut events);
        let after = w
            .gangs
            .iter()
            .filter(|g| {
                g.standing != crate::faction::Standing::Foes
                    && g.standing != crate::faction::Standing::Friends
                    && g.members
                        .iter()
                        .any(|m| w.actor(*m).alive && w.actor(*m).pos.level == MAZE)
            })
            .count();
        assert_eq!(after, 0);
        assert_eq!(unpaid > 0, messages(&events).contains("paid for you"));
        // Its purse falls with it.
        let mut events = Vec::new();
        let fell = w.actor(h.actor).pos;
        w.hand_falls(h.actor, &mut events);
        let gold = w.levels[MAZE]
            .cell(fell.x, fell.y)
            .unwrap()
            .items
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::Coins && w.item(*i).count >= 20);
        assert!(gold);
    }

    #[test]
    fn it_stands_again_after_three_restocks_unless_its_vessel_is_broken() {
        let mut w = far(7);
        let h = w.hands()[0].clone();
        w.player_mut().dread = 6;
        let mut events = Vec::new();
        w.actors[h.actor.0 as usize].alive = false;
        w.hand_falls(h.actor, &mut events);
        assert!(!w.hands()[0].stands());
        let said = messages(&events);
        assert!(said.contains("it will be back"), "{said}");
        assert!(said.contains(&w.districts[h.vessel_district as usize].name));
        assert_eq!(w.player().dread, 1);
        let mut broken = w.clone();
        for n in 1..=3 {
            w.restocks += 1;
            let mut events = Vec::new();
            w.hands_restock(&mut events);
            assert_eq!(w.hands()[0].stands(), n == 3, "restock {n}");
        }
        let back = w.hands()[0].actor;
        assert_ne!(back, h.actor);
        assert!(w.actor(back).alive);
        assert_eq!(w.actor(back).kind, ActorKind::HandOfTheLich);

        // The other way: the vessel found and broken first.
        let vessel = h.vessel.unwrap();
        let (_, beside) = broken.hand_vessel().unwrap();
        stand(&mut broken, beside);
        // Hidden, it cannot be touched.
        let target = InteractionTarget::Structure(vessel);
        let events = broken.perform(Action::Interact(target, Interaction::Smash));
        assert!(messages(&events).contains("can't reach"));
        let mut events = Vec::new();
        assert_eq!(broken.find_caches(&mut events), 1);
        assert!(messages(&events).contains("jar of black stone"));
        let at = broken.structure(vessel).pos;
        assert!(broken
            .interactions_at(at)
            .contains(&(target, Interaction::Smash)));
        let events = broken.perform(Action::Interact(target, Interaction::Smash));
        assert!(messages(&events).contains("will lie where they fell"));
        assert!(broken.hands()[0].broken);
        for _ in 0..5 {
            broken.restocks += 1;
            broken.hands_restock(&mut Vec::new());
        }
        assert!(!broken.hands()[0].stands());
    }

    #[test]
    fn a_standing_hand_wakes_tombs_next_door() {
        let mut risen = 0;
        for seed in [7, 8, 9] {
            let mut w = far(seed);
            let own = w.hands()[0].district;
            let links = w.districts[own as usize].links.clone();
            let before: Vec<ActorId> = w.actors().map(|(id, _)| id).collect();
            w.restocks += 1;
            let n = w.hands_restock(&mut Vec::new());
            assert!(n <= SPREADS.1 as u32);
            for (id, a) in w.actors().filter(|(id, _)| !before.contains(id)) {
                let d = w.zone_at(a.pos) as u8 - 1;
                assert!(links.contains(&d), "{id:?} rose in district {d}");
            }
            risen += n;
        }
        assert!(risen > 0);
    }
}
