//! Looking and listening: passive and active Detection, listening for
//! what moves out of sight, and breaking a chest open.

use crate::action::cost;
use crate::actor::ActorId;
use crate::ai::{Heard, State};
use crate::check::{self, Difficulty, Modifier};
use crate::combat::Edge;
use crate::entity::{ItemKind, OpenState, StructureId, StructureKind, Stuck};
use crate::geom::{Dir8, GridPos};
use crate::noise::{loud, Distance, Sound};
use crate::rules::Skill;
use crate::world::{Event, World};

/// How close a hidden thing must be for a passing glance to catch it.
pub const GLANCE_RADIUS: u32 = 2;

impl World {
    /// The sound of something handled, and the dead woken if it was
    /// theirs.
    pub(crate) fn handled(
        &mut self,
        taken_at: Option<GridPos>,
        sound: Sound,
        events: &mut Vec<Event>,
    ) {
        let here = self.player().pos;
        self.make_noise(here, loud::HANDLE, sound, ActorId::PLAYER, true, events);
        if let Some(at) = taken_at.filter(|at| *at != here || sound == Sound::ItemTake) {
            self.disturb(at, events);
        }
    }

    /// What the hand hears of a thing taken up or let fall: coins and
    /// small metal goods chink, a jewel or a mask is something to stop
    /// for, iron rings on the floor. Nothing in the field hears these.
    pub(crate) fn goods_cue(
        &mut self,
        item: crate::entity::ItemId,
        dropped: bool,
        events: &mut Vec<Event>,
    ) {
        use crate::entity::{ItemCategory, ItemKind as K};
        let kind = self.item(item).kind;
        let sound = if dropped {
            matches!(kind.category(), ItemCategory::Weapon | ItemCategory::Tool)
                .then_some(Sound::MetalDrop)
        } else {
            match kind {
                K::Coins
                | K::Ring
                | K::Necklace
                | K::Torc
                | K::Brooch
                | K::ArmRing
                | K::Plate
                | K::Goblet
                | K::Chalice
                | K::Earring
                | K::Hairpin
                | K::BeltBuckle
                | K::CloakChain
                | K::SealRing
                | K::WideCuff
                | K::Anklet
                | K::HandBell => Some(Sound::Coins),
                K::Gem
                | K::GemRing
                | K::GemNecklace
                | K::BurialMask
                | K::Figurine
                | K::Earrings
                | K::Circlet
                | K::CollarPlate
                | K::SmallGod
                | K::IvoryBox => Some(Sound::NotableFind),
                _ => None,
            }
        };
        if let Some(sound) = sound {
            crate::noise::cue(events, sound, self.player().pos);
        }
        if !dropped {
            self.gather_game(item, events);
        }
    }

    /// Creatures near the looter that are not yet known for what they are.
    fn hidden_near(&self, radius: u32) -> Vec<ActorId> {
        let here = self.player().pos;
        self.actors()
            .filter(|(_, a)| {
                a.alive
                    && !a.revealed
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= radius
                    && self.is_visible(a.pos)
            })
            .map(|(id, _)| id)
            .collect()
    }

    fn reveal(&mut self, id: ActorId, events: &mut Vec<Event>) {
        self.actors[id.0 as usize].revealed = true;
        events.push(Event::Message(
            "Those bones are laid out too neatly, and there is no dust on the hands. That heap will stand up: it is a bone-walker.".into(),
        ));
    }

    /// Passive Detection: one roll at -2 the first time a hidden thing
    /// comes within two tiles. Only a success is shown.
    pub(crate) fn glance_about(&mut self, events: &mut Vec<Event>) {
        self.read_kerbs(events);
        for id in self.hidden_near(GLANCE_RADIUS) {
            if self.actor(id).glanced {
                continue;
            }
            self.actors[id.0 as usize].glanced = true;
            if self.passing_check(events) {
                self.reveal(id, events);
            }
        }
    }

    fn passing_check(&mut self, events: &mut Vec<Event>) -> bool {
        let character = self.player().character.clone();
        let mut modifiers = self.detection_modifiers();
        if !character.has(crate::perk::Perk::EyeForStone) {
            modifiers.push(Modifier::new("in passing", -2));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            Difficulty::Standard,
            modifiers,
        );
        if !result.success {
            return false;
        }
        events.push(Event::Check(result));
        true
    }

    /// Marks follow sight. Opening a door dismisses its mark for good,
    /// even if the player later closes it.
    pub fn noticed_walls(&self) -> impl Iterator<Item = GridPos> + '_ {
        self.cairns
            .noticed
            .iter()
            .map(|&id| self.structure(id).pos)
            .filter(|&p| self.is_visible(p))
    }

    /// Run after sight has caught up with a step or stair. Only inspect
    /// the cells in reach, in a fixed order, rather than every crypt.
    pub(crate) fn check_walls(&mut self, before: GridPos, events: &mut Vec<Event>) {
        self.cairns.noticed.retain(|id| {
            let st = &self.structures[id.0 as usize];
            !st.gone && !st.hidden && st.state == OpenState::Closed
        });
        let here = self.player().pos;
        if here == before || self.at_camp() || self.over.is_some() || self.player().health.is_down()
        {
            return;
        }
        let mut nearby = Vec::new();
        let r = GLANCE_RADIUS as i32;
        for y in here.y - r..=here.y + r {
            for x in here.x - r..=here.x + r {
                let Some(cell) = self.levels[here.level].cell(x, y) else {
                    continue;
                };
                for &id in &cell.structures {
                    let st = self.structure(id);
                    if !st.hidden || st.gone || !self.is_visible(st.pos) {
                        continue;
                    }
                    if (st.kind == StructureKind::SecretDoor || self.is_wall_cache(id))
                        && st.pos.distance(here) <= GLANCE_RADIUS
                        && !self.cairns.glanced.contains(&id)
                    {
                        if let Some(dir) = Dir8::toward(here, st.pos) {
                            nearby.push((id, dir));
                        }
                    }
                }
            }
        }
        for (id, dir) in nearby {
            self.cairns.glanced.push(id);
            if !self.passing_check(events) {
                continue;
            }
            let st = self.structure(id);
            let words = &crate::text::text().secrets;
            let message = match st.kind {
                StructureKind::SecretDoor => &words.glimpse_door,
                StructureKind::Niche => &words.glimpse_niche,
                _ => &words.glimpse_stone,
            };
            events.push(Event::Message(message.replace("{dir}", dir.name())));
            self.uncover_structure(id);
            self.cairns.noticed.push(id);
            self.interrupt_travel(events);
        }
    }

    fn detection_modifiers(&self) -> Vec<Modifier> {
        let mut out = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            out.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        if self.sight().brightness(self.player().pos) <= crate::light::DIM_LIGHT {
            out.push(Modifier::new("poor light", -1));
        }
        out.extend(self.narrow_sight());
        out
    }

    /// Five turns going over the eight tiles around. One Detection roll
    /// is set against everything hidden there.
    pub(crate) fn player_search(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let character = self.player().character.clone();
        let mut modifiers = self.detection_modifiers();
        modifiers.extend(self.pace_modifier());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            Difficulty::Standard,
            modifiers,
        );
        let success = result.success;
        let (total, critical) = (result.total, result.critical);
        events.push(Event::Check(result));
        self.make_noise(
            here,
            loud::SEARCH,
            Sound::ItemTake,
            ActorId::PLAYER,
            true,
            events,
        );
        let mut found = 0;
        if success {
            for id in self.hidden_near(1) {
                self.reveal(id, events);
                found += 1;
            }
            // A door swollen into its frame shows at the edges.
            let doors: Vec<StructureId> = (0..self.structures.len() as u32)
                .map(StructureId)
                .filter(|s| {
                    let st = self.structure(*s);
                    st.stuck == Stuck::Unknown && st.pos.is_adjacent(here)
                })
                .collect();
            for door in doors {
                self.structures[door.0 as usize].stuck = Stuck::Known;
                events.push(Event::Message(
                    "The door has swollen into its frame. It will not open without force.".into(),
                ));
                found += 1;
            }
        }
        if success {
            found += self.find_caches(events);
        }
        found += self.puzzle_search(total, events);
        found += self.anchor_search(events);
        // A pole goes ahead of the hand, into every crack of the floor.
        let pole = self.holds(ItemKind::ProbingPole);
        let probed = total
            + if pole {
                crate::brew::recipes().pole_bonus
            } else {
                0
            };
        found += self.search_for_traps(probed, critical, events);
        if success {
            found += self.search_for_unmarked(events);
        }
        if found == 0 {
            events.push(Event::Message(
                "You go over the floor and the walls around you and find nothing.".into(),
            ));
        }
        self.paced(cost::SEARCH)
    }

    /// Three turns keeping still. What moves nearby is heard by its
    /// direction: the better the Detection roll, the further.
    pub(crate) fn player_listen(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let character = self.player().character.clone();
        let mut modifiers = self.detection_modifiers();
        modifiers.extend(self.pace_modifier());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            Difficulty::Standard,
            modifiers,
        );
        let reach = if result.success {
            8 + 2 * result.degrees as i32
        } else {
            4
        };
        events.push(Event::Check(result));
        let maps = self.noise_maps(here, reach);
        let mut heard: Vec<Heard> = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.mind.state != State::Dormant
                    && !(a.pos.level == here.level && self.is_visible(a.pos))
            })
            .filter_map(|(_, a)| {
                let left = maps
                    .iter()
                    .filter(|(level, _)| *level == a.pos.level)
                    .map(|(_, map)| map.at(a.pos.x, a.pos.y))
                    .max()
                    .unwrap_or(0);
                let above = match a.pos.level.cmp(&here.level) {
                    std::cmp::Ordering::Less => Some(true),
                    std::cmp::Ordering::Greater => Some(false),
                    std::cmp::Ordering::Equal => None,
                };
                (left > 0).then(|| Heard {
                    sound: a.kind.step_sound().0,
                    dir: Dir8::toward(here, a.pos).filter(|_| above.is_none()),
                    // What is left of the listening is how near it is.
                    distance: Distance::from_loudness(left * 6 / reach.max(1)),
                    above,
                })
            })
            .collect();
        heard.dedup();
        if heard.is_empty() {
            events.push(Event::Message(
                "You hold your breath and listen. Nothing moves that you can hear.".into(),
            ));
        }
        events.extend(heard.into_iter().map(Event::Heard));
        self.paced(cost::LISTEN)
    }

    fn break_modifiers(&self) -> Vec<Modifier> {
        let mut modifiers = Vec::new();
        if self.wielded().1.two_handed {
            modifiers.push(Modifier::new("two-handed weapon", 2));
        }
        modifiers.extend(self.pace_modifier());
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        modifiers
    }

    /// Chance in percent of breaking a chest open right now.
    pub fn break_chance(&self) -> u32 {
        check::chance(
            &self.player().character,
            Skill::Might,
            Difficulty::Easy,
            &self.break_modifiers(),
        )
    }

    /// Whether what the looter has in hand will break a chest: an axe,
    /// or anything blunt.
    pub fn can_break_open(&self) -> bool {
        let (item, weapon) = self.wielded();
        item.is_some_and(|i| {
            weapon.edge == Edge::Blunt
                || matches!(
                    self.item(i).kind,
                    ItemKind::Axe | ItemKind::Handaxe | ItemKind::TwoHandedAxe | ItemKind::Halberd
                )
        })
    }

    /// Smashes a shut chest open with an axe or something heavy: Might
    /// at Easy, ten turns and two points of stamina a try, and heard
    /// a long way off.
    pub(crate) fn break_open(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at) = (st.kind, st.pos);
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        if kind != StructureKind::Chest || st.state != OpenState::Closed {
            return fail("There is nothing there to break open.");
        }
        if !self.player().pos.is_adjacent(at) {
            return fail("You can't reach that.");
        }
        if !self.can_break_open() {
            return fail("You need an axe or something heavy in hand to break it.");
        }
        if self.player().stamina <= 0 {
            return fail("You are too spent to try. Rest first.");
        }
        let modifiers = self.break_modifiers();
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Might,
            Difficulty::Easy,
            modifiers,
        );
        let player = self.player_mut();
        player.stamina = (player.stamina - 2).max(0);
        let (success, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        self.make_noise(
            at,
            loud::BREAK_CHEST,
            Sound::WoodBreak,
            ActorId::PLAYER,
            true,
            events,
        );
        if success {
            let st = &mut self.structures[id.0 as usize];
            st.state = OpenState::Open;
            st.broken = true;
            let storage = st.container;
            self.cairn_damage(at, events);
            let line = if self.hushed(ActorId::PLAYER, Sound::WoodBreak) {
                crate::artifacts::words().hushed_lid.clone()
            } else {
                "The lid splits and the chest bursts open. Half the barrow will have heard that."
                    .into()
            };
            events.push(Event::Message(line));
            events.extend(storage.map(Event::ContainerOpened));
            self.wood_from(at, events);
            self.disturb(at, events);
        } else {
            events.push(Event::Message("The chest booms and holds.".into()));
            if fumble {
                let player = self.player_mut();
                player.stamina = (player.stamina - 2).max(0);
                events.push(Event::Message(
                    "The blow jars up your arms and leaves them numb.".into(),
                ));
            }
        }
        self.paced(cost::BREAK)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn lit(rows: &[&str], background: Background, seed: u64) -> World {
        let mut w = World::from_rows(rows, background, seed);
        let here = w.player().pos;
        let torch = w
            .spawn_item(ItemKind::Torch, crate::entity::ItemLocation::Ground(here))
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
        w
    }

    const TOMB: &[&str] = &["######", "#@.b.#", "#....#", "######"];

    #[test]
    fn a_search_finds_out_the_heap_of_bones() {
        let mut found = 0;
        for seed in 0..40 {
            let mut w = lit(TOMB, Background::Thief, seed);
            let walker = w.find(ActorKind::BoneWalker);
            w.actors[walker.0 as usize].glanced = true;
            w.player_mut().pos = at(2, 1);
            w.refresh_sight();
            assert_eq!(w.actor_name(walker), "heap of bones");
            let turn = w.turn();
            let events = w.perform(Action::Search);
            assert_eq!(w.turn() - turn, 5);
            let Some(Event::Check(roll)) = events.first() else {
                panic!("no roll in {events:?}")
            };
            assert_eq!(roll.skill, Skill::Detection);
            assert_eq!(roll.success, w.actor(walker).revealed);
            if roll.success {
                assert_eq!(w.actor_name(walker), "bone-walker");
                // Found out, not woken.
                assert_eq!(w.actor(walker).mind.state, State::Dormant);
                found += 1;
            }
        }
        assert!(found > 20 && found < 40, "found {found} of 40");
    }

    #[test]
    fn a_glance_in_passing_is_one_roll_at_minus_two() {
        let mut found = 0;
        for seed in 0..200 {
            let mut w = lit(TOMB, Background::Barbarian, seed);
            let walker = w.find(ActorKind::BoneWalker);
            // Three tiles off, then two: the roll is made on coming near.
            assert!(!w.actor(walker).glanced);
            w.perform(Action::Move(Dir8::S));
            assert!(w.actor(walker).glanced);
            found += w.actor(walker).revealed as u32;
            // And only once.
            let was = w.actor(walker).revealed;
            w.perform(Action::Move(Dir8::N));
            w.perform(Action::Move(Dir8::S));
            assert_eq!(w.actor(walker).revealed, was);
        }
        // Wits 2, Detection 1, -2 in passing: 9 or more on 2d6.
        assert!((35..=80).contains(&found), "found {found} of 200");
    }

    const PASSAGE: &[&str] = &["#######", "#@..#.#", "#######"];

    fn hide(w: &mut World, kind: StructureKind, pos: GridPos) -> StructureId {
        if kind == StructureKind::SecretDoor {
            w.levels[pos.level].set_tile(pos.x, pos.y, crate::Tile::Doorway);
        }
        let id = w.spawn_structure(kind, pos);
        w.structures[id.0 as usize].hidden = true;
        id
    }

    fn doubles(w: &mut World, die: i32) {
        w.play_rng = (0..1000)
            .map(crate::rng::Rng::new)
            .find(|r| {
                let mut r = r.clone();
                (r.range(1, 6), r.range(1, 6)) == (die, die)
            })
            .unwrap();
    }

    #[test]
    fn spotting_a_wall_stops_the_walk_and_marks_it_until_opened() {
        let words = &crate::text::text().secrets;
        for (kind, clue) in [
            (StructureKind::Flagstone, &words.glimpse_stone),
            (StructureKind::Niche, &words.glimpse_niche),
            (StructureKind::SecretDoor, &words.glimpse_door),
        ] {
            let mut w = lit(PASSAGE, Background::Barbarian, 7);
            let wall = at(4, 1);
            let id = hide(&mut w, kind, wall);
            doubles(&mut w, 6);
            let events = w.perform(Action::Travel(3, 1));
            assert_eq!(w.player().pos, at(2, 1));
            assert!(w.walk().is_none());
            assert!(events.contains(&Event::Message(clue.replace("{dir}", "east"))));
            assert!(events.iter().any(|e| matches!(e, Event::Check(c) if
                c.skill == Skill::Detection && c.difficulty == Some(Difficulty::Standard)
                && c.modifiers.contains(&Modifier::new("in passing", -2)))));
            assert!(!w.structure(id).hidden);
            assert_eq!(w.structure(id).state, OpenState::Closed);
            assert!(w.noticed_walls().eq([wall]));

            w.perform(Action::Move(Dir8::E));
            let target = InteractionTarget::Structure(id);
            let open = if kind == StructureKind::SecretDoor {
                assert_eq!(w.structure(id).kind, StructureKind::Door);
                Interaction::Open
            } else {
                Interaction::Rummage
            };
            assert!(w.interactions_at(wall).contains(&(target, open)));
            w.interact(target, open);
            assert_eq!(w.structure(id).state, OpenState::Open);
            if kind == StructureKind::SecretDoor {
                w.interact(target, Interaction::Close);
                assert_eq!(w.structure(id).state, OpenState::Closed);
            }
            assert!(w.noticed_walls().next().is_none());
        }
    }

    #[test]
    fn a_missed_glance_stays_missed_after_loading_but_search_can_find_it() {
        let mut w = lit(PASSAGE, Background::Thief, 7);
        let wall = at(4, 1);
        let stone = hide(&mut w, StructureKind::Flagstone, wall);
        let floor = hide(&mut w, StructureKind::Flagstone, at(3, 1));
        let coffin = hide(&mut w, StructureKind::Coffin, at(2, 0));
        doubles(&mut w, 1);
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(w.cairns.glanced, [stone]);
        assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
        assert!(w.structure(floor).hidden && w.structure(coffin).hidden);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        w.refresh_sight();
        w.perform(Action::Move(Dir8::W));
        doubles(&mut w, 6);
        w.perform(Action::Move(Dir8::E));
        w.perform(Action::Move(Dir8::E));
        assert!(w.structure(stone).hidden && w.interactions_at(wall).is_empty());
        assert_eq!(w.cairns.glanced, [stone]);
        doubles(&mut w, 6);
        w.perform(Action::Search);
        assert!(!w.structure(stone).hidden);
        assert!(w.noticed_walls().next().is_none());
    }

    #[test]
    fn eye_for_stone_still_needs_sight_and_a_mark_follows_the_light() {
        let mut w = World::from_rows(PASSAGE, Background::Thief, 7);
        assert!(w.player_mut().character.set_skill(Skill::Detection, 4, 100));
        let wall = at(4, 1);
        let niche = hide(&mut w, StructureKind::Niche, wall);
        w.perform(Action::Move(Dir8::E));
        assert!(!w.is_visible(wall) && w.cairns.glanced.is_empty());
        doubles(&mut w, 6);
        let events = w.perform(Action::Move(Dir8::E));
        assert!(events.iter().any(|e| matches!(e, Event::Check(c) if
            c.skill == Skill::Detection && c.modifiers.contains(&Modifier::new("poor light", -1))
            && !c.modifiers.iter().any(|m| m.label == "in passing"))));
        assert!(w.noticed_walls().eq([wall]));
        w.perform(Action::Move(Dir8::W));
        assert!(w.noticed_walls().next().is_none());
        w.perform(Action::Move(Dir8::E));
        assert!(w.noticed_walls().eq([wall]));
        assert_eq!(w.cairns.glanced, [niche]);
    }

    #[test]
    fn a_search_shows_a_door_swollen_shut() {
        let rows: &[&str] = &["#####", "#@+.#", "#####"];
        for seed in 0..30 {
            let mut w = lit(rows, Background::Thief, seed);
            let door = w.levels[1].cell(2, 1).unwrap().structures[0];
            w.structures[door.0 as usize].stuck = Stuck::Unknown;
            let events = w.perform(Action::Search);
            let Some(Event::Check(roll)) = events.first() else {
                panic!()
            };
            let known = w.structure(door).stuck == Stuck::Known;
            assert_eq!(roll.success, known);
        }
    }

    #[test]
    fn listening_gives_a_direction_and_never_a_place() {
        let rows: &[&str] = &[
            "###########",
            "#@..#...s.#",
            "#...#.....#",
            "#.........#",
            "###########",
        ];
        let mut heard_it = 0;
        for seed in 0..30 {
            let mut w = World::from_rows(rows, Background::Thief, seed);
            let turn = w.turn();
            let events = w.perform(Action::Listen);
            assert_eq!(w.turn() - turn, 3);
            let heard: Vec<&Heard> = events
                .iter()
                .filter_map(|e| match e {
                    Event::Heard(h) => Some(h),
                    _ => None,
                })
                .collect();
            if let Some(h) = heard.first() {
                assert_eq!(h.sound, Sound::ShamblerDrag);
                assert_eq!(h.dir, Some(Dir8::E));
                assert!(h
                    .describe()
                    .starts_with("You hear slow, dragging steps to the east"));
                heard_it += 1;
            } else {
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::Message(m) if m.contains("Nothing moves"))));
            }
        }
        assert!(heard_it > 5, "heard it {heard_it} times of 30");
        // The dormant make no sound to hear.
        let rows: &[&str] = &["######", "#@#b.#", "#....#", "######"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let events = w.perform(Action::Listen);
        assert!(!events.iter().any(|e| matches!(e, Event::Heard(_))));
    }

    #[test]
    fn a_chest_is_broken_with_an_axe_and_not_with_a_knife() {
        let rows: &[&str] = &["#####", "#@C.#", "#####"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let chest = w.levels[1].cell(2, 1).unwrap().structures[0];
        let target = InteractionTarget::Structure(chest);
        assert!(w
            .interactions_at(at(2, 1))
            .contains(&(target, Interaction::Break)));
        let turn = w.turn();
        w.interact(target, Interaction::Break);
        assert_eq!(w.turn(), turn, "a dagger is no use");
        assert_eq!(w.structure(chest).state, OpenState::Closed);

        let mut w = World::from_rows(rows, Background::Barbarian, 1);
        let mut tries = 0;
        while w.structure(chest).state == OpenState::Closed {
            tries += 1;
            assert!(tries < 10);
            let turn = w.turn();
            let events = w.interact(target, Interaction::Break);
            assert_eq!(w.turn() - turn, 10);
            assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
            // Loudness 7: that is +0.03 alarm for each of the ten turns.
            assert_eq!(w.alarm_x100[1], 30 * tries);
        }
        assert!(w.structure(chest).broken);
        // It will not shut again.
        let events = w.interact(target, Interaction::Close);
        assert_eq!(w.structure(chest).state, OpenState::Open);
        assert!(matches!(&events[0], Event::Message(m) if m.contains("in pieces")));
        assert!(!w
            .interactions_at(at(2, 1))
            .contains(&(target, Interaction::Break)));
    }
}
