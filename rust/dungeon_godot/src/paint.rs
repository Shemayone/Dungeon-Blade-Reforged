//! Placeholder graphics. The sprites of the original project were not
//! available, so everything is drawn from simple shapes. Each function
//! paints into a `size` x `size` square whose top-left corner is `at`.

use dungeon_core::tile::{WallPiece, MOUND_ENTRANCE};
use dungeon_core::{ItemKind, OpenState, Structure, StructureKind, Tile};
use godot::classes::CanvasItem;
use godot::prelude::*;

pub const TILE: f32 = 32.0;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba8(r, g, b, 255)
}

/// Rectangle given in 0..1 fractions of the cell.
fn part(at: Vector2, size: f32, x: f32, y: f32, w: f32, h: f32) -> Rect2 {
    Rect2::new(at + Vector2::new(x, y) * size, Vector2::new(w, h) * size)
}

pub fn tile(c: &mut Gd<CanvasItem>, t: Tile, at: Vector2) {
    let s = TILE;
    let full = part(at, s, 0.0, 0.0, 1.0, 1.0);
    let floor = |variant: u8| {
        let v = 96 + (variant as i32 % 4) * 6;
        rgb(v as u8, v as u8, (v + 4) as u8)
    };
    match t {
        Tile::Void => c.draw_rect(full, rgb(12, 11, 14)),
        Tile::Grass { variant } => {
            let v = (variant % 7) as i32;
            c.draw_rect(
                full,
                rgb((58 + v * 2) as u8, (112 + v * 4) as u8, (52 + v) as u8),
            );
            // A tuft or two so the field is not flat.
            let tx = 0.15 + 0.1 * (variant % 6) as f32;
            let ty = 0.2 + 0.12 * (variant % 5) as f32;
            c.draw_rect(part(at, s, tx, ty, 0.06, 0.16), rgb(84, 150, 70));
            c.draw_rect(
                part(at, s, tx + 0.1, ty + 0.05, 0.06, 0.12),
                rgb(74, 138, 62),
            );
        }
        Tile::StoneFloor { variant } => {
            c.draw_rect(full, floor(variant));
            c.draw_rect_ex(full, rgb(84, 84, 90))
                .filled(false)
                .width(1.0)
                .done();
        }
        Tile::Doorway => c.draw_rect(full, floor(0)),
        Tile::Wall(piece) => {
            c.draw_rect(full, rgb(52, 50, 58));
            let light = rgb(120, 116, 128);
            match piece {
                WallPiece::Horizontal(v) => {
                    c.draw_rect(part(at, s, 0.0, 0.35, 1.0, 0.3), light);
                    c.draw_rect(
                        part(at, s, 0.2 + 0.25 * v as f32, 0.35, 0.05, 0.3),
                        rgb(52, 50, 58),
                    );
                }
                WallPiece::Left | WallPiece::Right => {
                    c.draw_rect(part(at, s, 0.35, 0.0, 0.3, 1.0), light)
                }
                WallPiece::BottomLeft => {
                    c.draw_rect(part(at, s, 0.35, 0.0, 0.3, 0.65), light);
                    c.draw_rect(part(at, s, 0.35, 0.35, 0.65, 0.3), light);
                }
                WallPiece::BottomRight => {
                    c.draw_rect(part(at, s, 0.35, 0.0, 0.3, 0.65), light);
                    c.draw_rect(part(at, s, 0.0, 0.35, 0.65, 0.3), light);
                }
            }
        }
        Tile::StairsDown | Tile::StairsUp => {
            c.draw_rect(full, floor(0));
            let up = t == Tile::StairsUp;
            for i in 0..4 {
                let shade = if up { 150 + i * 22 } else { 216 - i * 22 } as u8;
                c.draw_rect(
                    part(at, s, 0.1, 0.1 + 0.2 * i as f32, 0.8, 0.2),
                    rgb(shade, shade, shade),
                );
            }
        }
        Tile::Mound(piece) if piece == MOUND_ENTRANCE => {
            c.draw_rect(full, rgb(96, 90, 84));
            c.draw_rect(part(at, s, 0.15, 0.1, 0.7, 0.9), rgb(14, 12, 16));
        }
        Tile::Mound(piece) => {
            // The mound tileset is 6 wide: rows shade from grassy top to the
            // stone front at the bottom.
            let row = (piece / 6) as i32;
            if row >= 4 {
                c.draw_rect(full, rgb(104, 98, 92));
                c.draw_rect(part(at, s, 0.0, 0.45, 1.0, 0.1), rgb(74, 70, 66));
            } else {
                c.draw_rect(full, rgb((70 + row * 9) as u8, (98 - row * 6) as u8, 50));
            }
        }
    }
}

pub fn structure(c: &mut Gd<CanvasItem>, st: &Structure, at: Vector2) {
    let s = TILE;
    let open = st.state == OpenState::Open;
    match st.kind {
        StructureKind::Statue => {
            c.draw_rect(part(at, s, 0.25, 0.8, 0.5, 0.15), rgb(150, 150, 156));
            c.draw_rect(part(at, s, 0.36, 0.3, 0.28, 0.5), rgb(214, 214, 220));
            c.draw_circle(
                at + Vector2::new(0.5, 0.2) * s,
                0.12 * s,
                rgb(226, 226, 232),
            );
        }
        StructureKind::Chest => {
            c.draw_rect(part(at, s, 0.15, 0.4, 0.7, 0.45), rgb(128, 82, 40));
            let lid = if open {
                part(at, s, 0.15, 0.12, 0.7, 0.12)
            } else {
                part(at, s, 0.15, 0.28, 0.7, 0.16)
            };
            c.draw_rect(lid, rgb(156, 104, 54));
            c.draw_rect(part(at, s, 0.45, 0.5, 0.1, 0.16), rgb(230, 190, 70));
        }
        StructureKind::Sarcophagus => {
            c.draw_rect(part(at, s, 0.1, 0.3, 0.8, 0.45), rgb(140, 138, 132));
            c.draw_rect(part(at, s, 0.16, 0.36, 0.68, 0.33), rgb(170, 168, 160));
            c.draw_rect(part(at, s, 0.46, 0.4, 0.08, 0.25), rgb(110, 108, 104));
        }
        StructureKind::Door => {
            let wood = rgb(120, 74, 36);
            if open {
                c.draw_rect(part(at, s, 0.0, 0.05, 0.15, 0.9), wood);
            } else {
                c.draw_rect(part(at, s, 0.1, 0.05, 0.8, 0.9), wood);
                c.draw_rect(part(at, s, 0.7, 0.45, 0.08, 0.1), rgb(230, 190, 70));
            }
        }
    }
}

pub fn item_color(kind: ItemKind) -> Color {
    match kind {
        ItemKind::Chainmail => rgb(150, 160, 172),
        ItemKind::Sword => rgb(206, 212, 220),
        ItemKind::Torch => rgb(236, 146, 44),
        ItemKind::Bag => rgb(176, 138, 88),
    }
}

/// Draws an item into a box of the given pixel size (ground cell or
/// inventory rectangle).
pub fn item(c: &mut Gd<CanvasItem>, kind: ItemKind, at: Vector2, size: Vector2) {
    let p = |x: f32, y: f32| at + Vector2::new(x * size.x, y * size.y);
    let col = item_color(kind);
    let thick = (size.x.min(size.y) * 0.12).max(2.0);
    match kind {
        ItemKind::Sword => {
            c.draw_line_ex(p(0.5, 0.08), p(0.5, 0.72), col)
                .width(thick)
                .done();
            c.draw_line_ex(p(0.25, 0.72), p(0.75, 0.72), rgb(150, 110, 50))
                .width(thick)
                .done();
            c.draw_line_ex(p(0.5, 0.72), p(0.5, 0.92), rgb(96, 62, 34))
                .width(thick)
                .done();
        }
        ItemKind::Torch => {
            c.draw_line_ex(p(0.5, 0.35), p(0.5, 0.92), rgb(110, 74, 40))
                .width(thick)
                .done();
            c.draw_circle(p(0.5, 0.25), size.x.min(size.y) * 0.2, col);
            c.draw_circle(p(0.5, 0.25), size.x.min(size.y) * 0.1, rgb(250, 226, 120));
        }
        ItemKind::Chainmail => {
            c.draw_rect(
                Rect2::new(p(0.25, 0.15), Vector2::new(0.5 * size.x, 0.7 * size.y)),
                col,
            );
            c.draw_rect(
                Rect2::new(p(0.08, 0.15), Vector2::new(0.84 * size.x, 0.22 * size.y)),
                col,
            );
            c.draw_rect(
                Rect2::new(p(0.4, 0.15), Vector2::new(0.2 * size.x, 0.1 * size.y)),
                rgb(60, 62, 70),
            );
        }
        ItemKind::Bag => {
            c.draw_circle(p(0.5, 0.6), size.x.min(size.y) * 0.3, col);
            c.draw_rect(
                Rect2::new(p(0.4, 0.15), Vector2::new(0.2 * size.x, 0.2 * size.y)),
                rgb(130, 98, 60),
            );
        }
    }
}

pub fn player(c: &mut Gd<CanvasItem>, at: Vector2, facing_right: bool) {
    let s = TILE;
    // A robed sorcerer, like the original's sprite name suggests.
    c.draw_rect(part(at, s, 0.28, 0.4, 0.44, 0.55), rgb(92, 52, 150));
    c.draw_circle(
        at + Vector2::new(0.5, 0.28) * s,
        0.16 * s,
        rgb(232, 196, 160),
    );
    c.draw_rect(part(at, s, 0.3, 0.06, 0.4, 0.14), rgb(70, 38, 120));
    let staff_x = if facing_right { 0.8 } else { 0.14 };
    c.draw_rect(part(at, s, staff_x, 0.15, 0.06, 0.8), rgb(130, 96, 56));
}
