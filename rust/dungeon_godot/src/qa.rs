//! What the playtest driver (`godot/tests/playtest.gd`) asks of the game:
//! the ground, the things and the lists as plain text, so that a script,
//! or whoever reads its output, can find the way without a screen. Only
//! `qa_pick` acts, and it does what Enter on that row would. The game
//! itself never calls any of it.

use dungeon_core::{ActorId, GridPos, OpenState, StructureKind};
use godot::prelude::*;

use crate::game::Game;

#[godot_api(secondary)]
impl Game {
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
            .and_then(|(c, _)| {
                self.world
                    .structures()
                    .find(|(_, s)| s.container == Some(c))
                    .map(|(_, s)| s.kind.name())
            })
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
                        StructureKind::Coffin => 'k',
                        StructureKind::Niche => 'n',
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
