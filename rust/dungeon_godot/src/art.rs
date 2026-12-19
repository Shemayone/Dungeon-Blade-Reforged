//! The original GameMaker sprites, exported as horizontal strips into
//! `godot/art` (one frame after another, left to right).
//!
//! Every draw function returns whether it drew something. When a sprite is
//! missing, or a thing has no art yet, the caller falls back to the simple
//! shapes in `paint`.

use std::collections::HashMap;

use dungeon_core::{EquipSlot, ItemKind, OpenState, Structure, StructureKind, Tile};
use godot::classes::{CanvasItem, ResourceLoader, Texture2D};
use godot::prelude::*;

use crate::paint::TILE;

/// File stem and width of one frame in pixels.
const SPRITES: &[(&str, f32)] = &[
    ("spr_grass_new", 64.0),
    ("spr_wall_tileset", 32.0),
    ("spr_barrows_tileset_2", 64.0),
    ("spr_chest", 32.0),
    ("spr_door", 32.0),
    ("spr_sarcophagus", 32.0),
    ("spr_statue", 32.0),
    ("spr_i_sword", 32.0),
    ("spr_i_torch", 32.0),
    ("spr_i_arm_chainmail_2", 32.0),
    ("spr_i_bag", 32.0),
    ("spr_i_sword_inv", 32.0),
    ("spr_i_arm_chainmail_inv", 32.0),
    ("spr_i_torch_inv", 16.0),
    ("spr_pc_sorcer_a", 32.0),
    ("spr_pc_sorcer_d", 32.0),
    ("UI_slots", 32.0),
    ("UI_cont_slots", 32.0),
];

/// Look of an inventory grid cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellLook {
    Plain = 0,
    Fits = 1,
    Blocked = 2,
}

#[derive(Default)]
pub struct Art {
    sprites: HashMap<&'static str, (Gd<Texture2D>, f32)>,
}

impl Art {
    pub fn load() -> Self {
        let mut sprites = HashMap::new();
        for &(name, frame_width) in SPRITES {
            let path = format!("res://art/{name}.png");
            if !ResourceLoader::singleton().exists(&path) {
                continue;
            }
            if let Ok(texture) = try_load::<Texture2D>(&path) {
                sprites.insert(name, (texture, frame_width));
            }
        }
        Self { sprites }
    }

    /// Draws one frame of a sprite stretched over `dest`. A frame past the
    /// end of the strip falls back to the last one.
    fn blit(&self, c: &mut Gd<CanvasItem>, name: &str, frame: u32, dest: Rect2) -> bool {
        let Some((texture, frame_width)) = self.sprites.get(name) else {
            return false;
        };
        let count = (texture.get_width() as f32 / frame_width).floor().max(1.0) as u32;
        let frame = frame.min(count - 1);
        let src = Rect2::new(
            Vector2::new(frame as f32 * frame_width, 0.0),
            Vector2::new(*frame_width, texture.get_height() as f32),
        );
        c.draw_texture_rect_region(texture, dest, src);
        true
    }

    /// Like `blit`, but keeps the sprite's proportions and centres it.
    fn blit_fitted(&self, c: &mut Gd<CanvasItem>, name: &str, frame: u32, area: Rect2) -> bool {
        let Some((texture, frame_width)) = self.sprites.get(name) else {
            return false;
        };
        let size = Vector2::new(*frame_width, texture.get_height() as f32);
        let scale = (area.size.x / size.x).min(area.size.y / size.y);
        let fitted = size * scale;
        self.blit(
            c,
            name,
            frame,
            Rect2::new(area.position + (area.size - fitted) / 2.0, fitted),
        )
    }

    fn cell_rect(at: Vector2) -> Rect2 {
        Rect2::new(at, Vector2::splat(TILE))
    }

    /// `door_closed` picks the shut look for a doorway.
    pub fn tile(&self, c: &mut Gd<CanvasItem>, tile: Tile, door_closed: bool, at: Vector2) -> bool {
        let dest = Self::cell_rect(at);
        match tile {
            Tile::Void => false,
            Tile::Grass { variant } => self.blit(c, "spr_grass_new", variant as u32, dest),
            Tile::Mound(piece) => {
                // The corner pieces of the mound are see-through.
                self.blit(c, "spr_grass_new", piece as u32 % 21, dest);
                self.blit(c, "spr_barrows_tileset_2", piece as u32, dest)
            }
            // The wall strip is laid out in the old tile numbers, from 10.
            Tile::Doorway => self.blit(
                c,
                "spr_wall_tileset",
                if door_closed { 14 } else { 13 },
                dest,
            ),
            other => self.blit(c, "spr_wall_tileset", other.legacy_id() - 10, dest),
        }
    }

    /// Frames come in pairs: plain, then highlighted.
    pub fn structure(
        &self,
        c: &mut Gd<CanvasItem>,
        st: &Structure,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        let (name, has_open_frames) = match st.kind {
            StructureKind::Statue => ("spr_statue", false),
            StructureKind::Chest => ("spr_chest", true),
            StructureKind::Sarcophagus => ("spr_sarcophagus", false),
            StructureKind::Door => ("spr_door", true),
        };
        let open = has_open_frames && st.state == OpenState::Open;
        self.blit(
            c,
            name,
            open as u32 * 2 + highlight as u32,
            Self::cell_rect(at),
        )
    }

    pub fn ground_item(
        &self,
        c: &mut Gd<CanvasItem>,
        kind: ItemKind,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        let name = match kind {
            ItemKind::Sword => "spr_i_sword",
            ItemKind::Torch => "spr_i_torch",
            ItemKind::ChainmailCoat => "spr_i_arm_chainmail_2",
            ItemKind::Bag => "spr_i_bag",
            _ => return false,
        };
        self.blit(c, name, highlight as u32, Self::cell_rect(at))
    }

    pub fn inventory_item(&self, c: &mut Gd<CanvasItem>, kind: ItemKind, area: Rect2) -> bool {
        let name = match kind {
            ItemKind::Sword => "spr_i_sword_inv",
            ItemKind::Torch => "spr_i_torch_inv",
            ItemKind::ChainmailCoat => "spr_i_arm_chainmail_inv",
            ItemKind::Bag => "spr_i_bag",
            _ => return false,
        };
        self.blit_fitted(c, name, 0, area)
    }

    pub fn player(
        &self,
        c: &mut Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        frame: u32,
    ) -> bool {
        let name = if facing_right {
            "spr_pc_sorcer_d"
        } else {
            "spr_pc_sorcer_a"
        };
        self.blit(c, name, frame % 6, Self::cell_rect(at))
    }

    /// Equipment slot frame. The strip has the labels painted in; slots it
    /// has no label for get the blank frame and return `false` from
    /// `slot_has_label`.
    pub fn slot(&self, c: &mut Gd<CanvasItem>, slot: EquipSlot, dest: Rect2) -> bool {
        let frame = if Self::slot_has_label(slot) {
            slot.index() as u32 + 1
        } else {
            0
        };
        self.blit(c, "UI_slots", frame, dest)
    }

    pub fn slot_has_label(slot: EquipSlot) -> bool {
        !matches!(slot, EquipSlot::Trinket | EquipSlot::Legs)
    }

    pub fn grid_cell(&self, c: &mut Gd<CanvasItem>, look: CellLook, dest: Rect2) -> bool {
        self.blit(c, "UI_cont_slots", look as u32, dest)
    }
}
