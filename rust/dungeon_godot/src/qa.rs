//! What the playtest driver (`godot/tests/playtest.gd`) asks of the game:
//! the ground, the things and the lists as plain text, so that a script,
//! or whoever reads its output, can find the way without a screen.
//! The combat and magic probes set up practice fields before play begins.

use dungeon_core::{
    ActorId, ActorKind, Background, Event, GridPos, ItemKind, OpenState, State, StructureKind,
    World,
};
use godot::prelude::*;

use crate::game::Game;

/// Open ground from the core fight tests. Keep the looter facing east
/// even with a foe to the west so a strike by key can be compared to a bump.
pub(crate) fn combat_arena(case: &str, seed: u64) -> Option<World> {
    use ActorKind::{
        BarrowBowman, BarrowHound, BoneWalker, CairnWalker, Ghoul, Keener, Oathman, PyreDead,
        Shambler, StoneWarden, Wight,
    };
    use Background::{Barbarian, Mage, Ranger, Thief, Warrior};
    let (kit, foes): (_, &[(ActorKind, i32, i32)]) = match case {
        "duel" => (Thief, &[(BoneWalker, -1, 0)]),
        "heavy" => (Barbarian, &[(Shambler, 1, 0)]),
        "bow" => (Ranger, &[(StoneWarden, 5, 0)]),
        "wound" => (Mage, &[(BoneWalker, 1, 0)]),
        "flanks" => (
            Warrior,
            &[(BoneWalker, -1, 0), (BoneWalker, 1, 0), (BoneWalker, 0, -1)],
        ),
        // A thief has the eye to read both of these the first time.
        "answer" => (Thief, &[(BoneWalker, 1, 0)]),
        "sweep" => (Thief, &[(Wight, 1, 0)]),
        // Moves of a weapon: through two at once, across three, thrown.
        "spear" => (Warrior, &[(BoneWalker, 1, 0), (BoneWalker, 2, 0)]),
        "axe" => (
            Barbarian,
            &[(BoneWalker, 1, -1), (BoneWalker, 1, 0), (BoneWalker, 1, 1)],
        ),
        "thrown" => (Thief, &[(Shambler, 4, 0)]),
        // Weapons nobody sets out with: shot, loaded and shot; whirled; and
        // through two from three tiles off.
        "crossbow" => (Ranger, &[(StoneWarden, 5, 0)]),
        "sling" => (Ranger, &[(StoneWarden, 5, 0)]),
        "pike" => (Warrior, &[(BoneWalker, 2, 0), (BoneWalker, 3, 0)]),
        // A gang stands between the looter and these.
        "strife" => (Warrior, &[(Ghoul, 5, -1), (Ghoul, 5, 1)]),
        // The dead with ways of their own.
        "heaps" => (
            Warrior,
            &[
                (BarrowHound, 2, 0),
                (BarrowBowman, 4, -1),
                (CairnWalker, 4, 2),
            ],
        ),
        "hound" => (Warrior, &[(BarrowHound, -4, 0)]),
        "bowman" => (Warrior, &[(BarrowBowman, -4, 0)]),
        "cairn" => (Warrior, &[(CairnWalker, 1, 0)]),
        "keener" => (Warrior, &[(Keener, -4, 0)]),
        "pyre" => (Warrior, &[(PyreDead, 3, 0)]),
        "oathman" => (Warrior, &[(Oathman, 1, 0)]),
        _ => return None,
    };
    let mut world = World::new_practice(seed, kit.name(), kit.character(), Some(kit));
    // One of them brings its own light, so it gets a tomb.
    let here = if case == "pyre" {
        GridPos::new(1, 46, 43)
    } else {
        GridPos::new(0, 36, 16)
    };
    for id in world.actors().skip(1).map(|(id, _)| id).collect::<Vec<_>>() {
        world.actor_mut(id).alive = false;
    }
    world.player_mut().pos = here;
    world.player_mut().facing_right = true;
    let now = world.time();
    for &(kind, dx, dy) in foes {
        let id = world.spawn_actor(kind, here.offset(dx, dy))?;
        let foe = world.actor_mut(id);
        foe.revealed = case != "heaps";
        foe.facing_right = dx < 0;
        if matches!(case, "bow" | "crossbow" | "sling" | "heaps") {
            foe.mind.state = State::Dormant;
        } else if case == "strife" {
            foe.mind.state = State::Idle;
        } else {
            foe.mind.state = State::Hunting;
            foe.mind.seen_at = now;
            foe.mind.last_known = Some(here);
        }
    }
    let in_hand = match case {
        "crossbow" => Some(ItemKind::Crossbow),
        "sling" => Some(ItemKind::Sling),
        "pike" => Some(ItemKind::Pike),
        _ => None,
    };
    if let Some(kind) = in_hand {
        world.qa_arm(kind)?;
    }
    if case == "axe" {
        // Bare arms, so that a blow is not turned into a graze and there is
        // the breath left for a second move.
        world.qa_dress("bare, hide kilt, fur boots");
    }
    if case == "strife" {
        world.spawn_gang(here.offset(2, 0), 3)?;
    }
    world.refresh_sight();
    Some(world)
}

/// Prepared situations only. Study and casting still go through the first
/// row of the normal rites screen, with the world's own dice.
pub(crate) fn magic_arena(case: &str, seed: u64) -> Option<World> {
    use dungeon_core::rite::RiteId;
    use dungeon_core::wound::{Location, Severity, Wound};
    use dungeon_core::{Action, InteractionTarget};

    let kit = Background::Mage;
    let mut world = World::new_practice(seed, kit.name(), kit.character(), Some(kit));
    for id in world.actors().skip(1).map(|(id, _)| id).collect::<Vec<_>>() {
        world.actor_mut(id).alive = false;
    }
    let here = if matches!(case, "light" | "critical" | "dark") {
        GridPos::new(1, 46, 43)
    } else {
        GridPos::new(0, 36, 16)
    };
    world.player_mut().pos = here;
    world.player_mut().facing_right = true;
    world.refresh_sight();

    let rite = match case {
        "rituals" => {
            world.qa_ritual_start();
            return Some(world);
        }
        "schools" => {
            world.qa_school_supplies()?;
            return Some(world);
        }
        "study" => {
            world.qa_write_scroll(RiteId::BlackFire)?;
            return Some(world);
        }
        "fire" | "miss" => RiteId::BlackFire,
        "light" | "critical" | "dark" => RiteId::CorpseLight,
        "mend" => RiteId::BloodMend,
        "still" => RiteId::StillTheRestless,
        "bones" => RiteId::CallTheBones,
        "shroud" => RiteId::Shroud,
        _ => return None,
    };
    world.teach(rite);
    match case {
        "fire" | "miss" | "still" | "shroud" => {
            let (kind, range) = match case {
                "fire" | "miss" => (ActorKind::Wight, 4),
                "still" => (ActorKind::BoneWalker, 2),
                _ => (ActorKind::BoneWalker, 4),
            };
            let id = world.spawn_actor(kind, here.offset(range, 0))?;
            let now = world.time();
            let foe = world.actor_mut(id);
            foe.revealed = true;
            foe.facing_right = false;
            foe.mind.state = State::Hunting;
            foe.mind.last_known = Some(here);
            foe.mind.seen_at = now;
            foe.met = true;
        }
        "mend" => world.player_mut().health.wounds.push(Wound {
            location: Location::Legs,
            severity: Severity::Serious,
            treated: false,
        }),
        "dark" => {
            let (lamp, command) = world.light_command()?;
            world.perform(Action::Interact(InteractionTarget::Item(lamp), command));
        }
        "bones" => {
            world.spawn_structure(StructureKind::Remains, here.offset(1, 0));
        }
        _ => {}
    }
    world.refresh_sight();
    Some(world)
}

/// Keep one action, including lines that scrolled off the visible log.
pub(crate) fn probe_events(events: &[Event]) -> String {
    events
        .iter()
        .map(|event| match event {
            Event::Attack(roll) => roll.describe(),
            Event::Message(text) => text.clone(),
            other => format!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[godot_api(secondary)]
impl Game {
    /// Select without confirming so the smoke uses the normal Enter key
    /// handler to start a throw or cast and to confirm the aimed tile.
    #[func]
    fn qa_highlight(&mut self, label: GString) -> bool {
        self.camp
            .as_mut()
            .is_some_and(|c| c.bind_mut().choose_containing(&label.to_string()))
    }

    #[func]
    fn qa_school_state(&self) -> GString {
        use dungeon_core::entity::ItemKind;
        use dungeon_core::liquids::Liquid;
        let world = &self.world;
        let oil = world
            .spills()
            .iter()
            .filter(|s| s.liquid == Liquid::Oil)
            .count();
        let state = format!(
            "tick {} pots {} scrolls {} books {} oil {} fire {}",
            world.time(),
            world.carried_count(ItemKind::Amphora),
            world.carried_count(ItemKind::SpellScroll),
            world.carried_count(ItemKind::ArcaneSpellbook),
            oil,
            world.small_fires().len(),
        );
        GString::from(state.as_str())
    }

    #[func]
    fn qa_magic_state(&self) -> GString {
        let w = &self.world;
        let later = w.later();
        let line = format!(
            "{}\n{} dread {} scrolls {}\n{} shroud_left {} bones_left {}",
            self.qa_combat_state(),
            w.sorcery_line(),
            w.player().dread,
            w.carried_scrolls().len(),
            w.later_line(),
            later.shroud_until.saturating_sub(w.turn()),
            later
                .called
                .map_or(0, |(_, until)| until.saturating_sub(w.turn()))
        );
        GString::from(line.as_str())
    }

    #[func]
    fn qa_combat_state(&self) -> GString {
        let p = self.world.player();
        let mut line = format!(
            "tick {} stamina {} wounds {:?} alive {} facing {}",
            self.world.time(),
            p.stamina,
            p.health.wounds,
            p.alive,
            if p.facing_right { "right" } else { "left" }
        );
        for (id, foe) in self.world.actors().skip(1).filter(|(_, a)| a.alive) {
            line += &format!(
                " | {} {:?} at {},{} hits_taken {} {:?}",
                id.0, foe.kind, foe.pos.x, foe.pos.y, foe.hits_taken, foe.mind.state
            );
        }
        GString::from(line.as_str())
    }

    /// For the playtest driver: every stair down on the crypt level.
    #[func]
    fn qa_stairs(&self) -> GString {
        let mut out = String::new();
        if let Some(level) = self.world.levels.get(1) {
            for y in 0..level.height {
                for x in 0..level.width {
                    if level.tile(x, y) == dungeon_core::Tile::StairsDown {
                        out += &format!("down {x},{y}\n");
                    }
                }
            }
        }
        for (at, state) in self.world.mounds() {
            out += &format!("mound {},{} {:?}\n", at.x, at.y, state);
        }
        GString::from(out.as_str())
    }

    /// For the test scripts: the name of the thing whose contents the
    /// pack screen shows beside the bag, or nothing.
    #[func]
    fn qa_shown(&self) -> GString {
        let name = self
            .open_storage
            .filter(|_| self.inventory_visible())
            .map(|(c, _)| self.world.storage_name(c))
            .unwrap_or_default();
        GString::from(name)
    }

    /// For the playtest driver: the open list's rows.
    #[func]
    fn qa_rows(&self) -> GString {
        GString::from(
            self.camp
                .as_ref()
                .map(|c| c.bind().qa_rows())
                .unwrap_or_default()
                .as_str(),
        )
    }

    /// For the playtest driver: choose a row by its label and deal.
    #[func]
    fn qa_pick(&mut self, label: GString) -> bool {
        let found = self
            .camp
            .as_mut()
            .is_some_and(|c| c.bind_mut().qa_select(&label.to_string()));
        if found {
            self.camp_deal_now();
        }
        found
    }

    /// For the playtest driver: walk to a known cell the way a click on
    /// open ground does. True while the walk is still going on.
    #[func]
    fn qa_go(&mut self, x: i32, y: i32) -> bool {
        self.act(dungeon_core::Action::Travel(x, y));
        self.world.walk().is_some()
    }

    /// For the playtest driver: is a walk or a long piece of work going on?
    #[func]
    fn qa_busy(&self) -> bool {
        self.world.walk().is_some() || self.world.task().is_some()
    }

    /// For the playtest driver: what the Use key would offer, one a line.
    #[func]
    fn qa_uses(&self) -> GString {
        let here = self.world.player().pos;
        let mut out = String::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let at = here.offset(dx, dy);
                for (_, action) in self.world.interactions_at(at) {
                    out += &format!("{},{} {}\n", at.x, at.y, action.label());
                }
            }
        }
        GString::from(out.as_str())
    }

    /// For the playtest driver: the ground around the looter as text.
    #[func]
    fn qa_map(&self, radius: i32) -> GString {
        let here = self.world.player().pos;
        let level = &self.world.levels[here.level];
        let mut out = String::new();
        for y in (here.y - radius)..=(here.y + radius) {
            out += &format!("{y:>3} |");
            for x in (here.x - radius)..=(here.x + radius) {
                let pos = GridPos::new(here.level, x, y);
                let Some(cell) = level.cell(x, y) else {
                    out.push(' ');
                    continue;
                };
                let ch = if pos == here {
                    '@'
                } else if self.world.actor_at(pos).is_some() {
                    'm'
                } else if let Some(s) = cell
                    .structures
                    .iter()
                    .map(|s| self.world.structure(*s))
                    .find(|s| {
                        !matches!(
                            s.kind,
                            StructureKind::Scenery(_) | StructureKind::Dressing(_)
                        )
                    })
                {
                    match s.kind {
                        StructureKind::Door => {
                            if s.state == OpenState::Open {
                                '\''
                            } else {
                                '+'
                            }
                        }
                        StructureKind::Chest => 'c',
                        StructureKind::Sarcophagus => 's',
                        StructureKind::Urn => 'u',
                        StructureKind::Coffin | StructureKind::Bridal(_) => 'k',
                        StructureKind::Niche => 'n',
                        StructureKind::PitGrave => 'p',
                        StructureKind::SecretDoor => 'S',
                        StructureKind::Shaft | StructureKind::ShaftFoot => 'o',
                        StructureKind::Rubble
                        | StructureKind::BrickedWall
                        | StructureKind::Portcullis
                        | StructureKind::Capstone
                        | StructureKind::BuriedEntrance => 'X',
                        _ => '&',
                    }
                } else if matches!(cell.tile, dungeon_core::Tile::StairsDown) {
                    '>'
                } else if matches!(cell.tile, dungeon_core::Tile::StairsUp) {
                    '<'
                } else if !cell.items.is_empty() {
                    '$'
                } else if matches!(cell.tile, dungeon_core::Tile::Water { .. }) {
                    '~'
                } else if matches!(cell.tile, dungeon_core::Tile::Bog { .. }) {
                    '"'
                } else if cell.tile.is_walkable() {
                    if self.world.is_remembered(pos) {
                        '.'
                    } else {
                        ','
                    }
                } else if matches!(cell.tile, dungeon_core::Tile::Tree { .. }) {
                    'T'
                } else if matches!(cell.tile, dungeon_core::Tile::Crag { .. }) {
                    '^'
                } else if cell.tile == dungeon_core::Tile::Void {
                    ' '
                } else {
                    '#'
                };
                out.push(ch);
            }
            out.push('\n');
        }
        GString::from(out.as_str())
    }

    /// For the playtest driver: everything within `radius` of the looter.
    #[func]
    fn qa_dump(&self, radius: i32) -> GString {
        let here = self.world.player().pos;
        let mut out = String::new();
        for (id, a) in self.world.actors() {
            if id == ActorId::PLAYER || !a.alive || a.pos.level != here.level {
                continue;
            }
            let d = (a.pos.x - here.x).abs().max((a.pos.y - here.y).abs());
            if d <= radius {
                out += &format!(
                    "A {:?} {},{} {}\n",
                    a.kind,
                    a.pos.x,
                    a.pos.y,
                    if self.world.is_visible(a.pos) {
                        "seen"
                    } else {
                        ""
                    }
                );
            }
        }
        let level = &self.world.levels[here.level];
        for y in (here.y - radius)..=(here.y + radius) {
            for x in (here.x - radius)..=(here.x + radius) {
                let Some(cell) = level.cell(x, y) else {
                    continue;
                };
                for s in &cell.structures {
                    let st = self.world.structure(*s);
                    if matches!(
                        st.kind,
                        StructureKind::Scenery(_) | StructureKind::Dressing(_)
                    ) {
                        continue;
                    }
                    out += &format!(
                        "S {:?} {},{} {:?}{}{}\n",
                        st.kind,
                        x,
                        y,
                        st.state,
                        if st.hidden { " hidden" } else { "" },
                        if st.gone { " gone" } else { "" }
                    );
                }
                for i in &cell.items {
                    out += &format!("I {} {},{}\n", self.world.item(*i).display_name(), x, y);
                }
                let t = level.tile(x, y);
                if matches!(
                    t,
                    dungeon_core::Tile::StairsDown | dungeon_core::Tile::StairsUp
                ) {
                    out += &format!("T {:?} {},{}\n", t, x, y);
                }
            }
        }
        GString::from(out.as_str())
    }
}
