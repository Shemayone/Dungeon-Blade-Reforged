//! Fallback graphics drawn from simple shapes, for things that have no
//! sprite in `art` yet. Each function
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

/// Draws an item into a box of the given pixel size (ground cell or
/// inventory rectangle).
pub fn item(c: &mut Gd<CanvasItem>, kind: ItemKind, at: Vector2, size: Vector2) {
    use ItemKind as K;
    let p = |x: f32, y: f32| at + Vector2::new(x * size.x, y * size.y);
    let boxed =
        |x: f32, y: f32, w: f32, h: f32| Rect2::new(p(x, y), Vector2::new(w * size.x, h * size.y));
    let unit = size.x.min(size.y);
    let thick = (unit * 0.12).max(2.0);
    let steel = rgb(206, 212, 220);
    let wood = rgb(120, 82, 44);
    let leather = rgb(140, 96, 58);
    let mail = rgb(150, 160, 172);
    let linen = rgb(214, 204, 176);
    let gold = rgb(232, 192, 72);

    match kind {
        // Blades: a long line with a crossguard and grip.
        K::Sword | K::TwoHandedSword | K::Dagger | K::Knife => {
            c.draw_line_ex(p(0.5, 0.08), p(0.5, 0.72), steel)
                .width(thick)
                .done();
            c.draw_line_ex(p(0.25, 0.72), p(0.75, 0.72), rgb(150, 110, 50))
                .width(thick)
                .done();
            c.draw_line_ex(p(0.5, 0.72), p(0.5, 0.92), rgb(96, 62, 34))
                .width(thick)
                .done();
        }
        // Hafted things: a shaft with a head whose shape tells them apart.
        K::Spear
        | K::Axe
        | K::Handaxe
        | K::TwoHandedAxe
        | K::Mace
        | K::TwoHandedMace
        | K::Pickaxe
        | K::Shovel => {
            c.draw_line_ex(p(0.5, 0.12), p(0.5, 0.94), wood)
                .width(thick)
                .done();
            match kind {
                K::Spear => c
                    .draw_line_ex(p(0.5, 0.02), p(0.5, 0.2), steel)
                    .width(thick * 1.6)
                    .done(),
                K::Mace | K::TwoHandedMace => c.draw_circle(p(0.5, 0.14), unit * 0.2, steel),
                K::Pickaxe => c
                    .draw_line_ex(p(0.12, 0.2), p(0.88, 0.2), steel)
                    .width(thick)
                    .done(),
                K::Shovel => c.draw_rect(boxed(0.3, 0.02, 0.4, 0.2), steel),
                _ => c.draw_rect(boxed(0.5, 0.06, 0.38, 0.22), steel),
            }
        }
        K::Crowbar => {
            // A bar with a hooked claw at the top.
            let iron = rgb(92, 96, 104);
            c.draw_line_ex(p(0.5, 0.16), p(0.5, 0.94), iron)
                .width(thick)
                .done();
            c.draw_line_ex(p(0.5, 0.16), p(0.72, 0.06), iron)
                .width(thick)
                .done();
            c.draw_line_ex(p(0.44, 0.94), p(0.56, 0.94), iron)
                .width(thick * 1.4)
                .done();
        }
        K::Rope => {
            // A coil: rings of hemp with a loose end.
            let hemp = rgb(196, 170, 112);
            for (r, w) in [(0.34, 1.0), (0.24, 1.0), (0.14, 0.8)] {
                c.draw_arc_ex(p(0.5, 0.5), unit * r, 0.0, std::f32::consts::TAU, 20, hemp)
                    .width(thick * w)
                    .done();
            }
            c.draw_line_ex(p(0.74, 0.7), p(0.9, 0.92), hemp)
                .width(thick * 0.8)
                .done();
        }
        K::Bow => {
            c.draw_arc_ex(p(0.3, 0.5), size.y * 0.42, -1.2, 1.2, 12, wood)
                .width(thick)
                .done();
            c.draw_line_ex(p(0.45, 0.1), p(0.45, 0.9), linen)
                .width(1.0)
                .done();
        }
        K::Shield => {
            c.draw_rect(boxed(0.12, 0.1, 0.76, 0.8), wood);
            c.draw_circle(p(0.5, 0.5), unit * 0.14, steel);
        }
        K::Torch => {
            c.draw_line_ex(p(0.5, 0.35), p(0.5, 0.92), wood)
                .width(thick)
                .done();
            c.draw_circle(p(0.5, 0.25), unit * 0.2, rgb(236, 146, 44));
            c.draw_circle(p(0.5, 0.25), unit * 0.1, rgb(250, 226, 120));
        }
        K::Scroll => {
            c.draw_rect(boxed(0.2, 0.3, 0.6, 0.4), linen);
            c.draw_rect(boxed(0.2, 0.3, 0.1, 0.4), rgb(170, 158, 130));
        }
        K::OilLamp | K::OilFlask => {
            c.draw_circle(p(0.5, 0.62), unit * 0.24, rgb(170, 110, 70));
            c.draw_rect(boxed(0.42, 0.2, 0.16, 0.24), rgb(140, 90, 56));
            if kind == K::OilLamp {
                c.draw_circle(p(0.5, 0.16), unit * 0.09, rgb(250, 226, 120));
            }
        }
        // Body armour and clothes: a coat shape in the cloth's colour.
        K::ChainmailCoat | K::LeatherCoat | K::LinenTunic => {
            let col = match kind {
                K::ChainmailCoat => mail,
                K::LeatherCoat => leather,
                _ => linen,
            };
            c.draw_rect(boxed(0.25, 0.15, 0.5, 0.7), col);
            c.draw_rect(boxed(0.08, 0.15, 0.84, 0.22), col);
            c.draw_rect(boxed(0.4, 0.15, 0.2, 0.1), rgb(60, 62, 70));
        }
        K::ChainmailCoif | K::LeatherCap => {
            let col = if kind == K::ChainmailCoif {
                mail
            } else {
                leather
            };
            c.draw_circle(p(0.5, 0.5), unit * 0.3, col);
            c.draw_rect(boxed(0.2, 0.5, 0.6, 0.3), col);
        }
        K::ChainmailLegs | K::LeatherLegs => {
            let col = if kind == K::ChainmailLegs {
                mail
            } else {
                leather
            };
            c.draw_rect(boxed(0.2, 0.1, 0.6, 0.25), col);
            c.draw_rect(boxed(0.2, 0.1, 0.25, 0.8), col);
            c.draw_rect(boxed(0.55, 0.1, 0.25, 0.8), col);
        }
        K::LeatherBoots | K::LinenBoots | K::Sandals => {
            let col = match kind {
                K::LeatherBoots => leather,
                K::LinenBoots => linen,
                _ => wood,
            };
            c.draw_rect(boxed(0.3, 0.2, 0.25, 0.6), col);
            c.draw_rect(boxed(0.3, 0.6, 0.5, 0.2), col);
        }
        K::Coins => {
            for (x, y) in [(0.35, 0.6), (0.6, 0.62), (0.48, 0.42)] {
                c.draw_circle(p(x, y), unit * 0.14, gold);
            }
        }
        K::Chalice => {
            c.draw_rect(boxed(0.28, 0.2, 0.44, 0.3), gold);
            c.draw_rect(boxed(0.45, 0.5, 0.1, 0.25), gold);
            c.draw_rect(boxed(0.32, 0.75, 0.36, 0.08), gold);
        }
        K::Amphora => {
            c.draw_circle(p(0.5, 0.5), unit * 0.34, rgb(178, 104, 62));
            c.draw_rect(boxed(0.4, 0.08, 0.2, 0.3), rgb(178, 104, 62));
            c.draw_rect(boxed(0.42, 0.7, 0.16, 0.22), rgb(150, 86, 50));
        }
        K::Gem => c.draw_circle(p(0.5, 0.5), unit * 0.2, rgb(90, 200, 220)),
        K::Plate => {
            c.draw_circle(p(0.5, 0.5), unit * 0.34, rgb(196, 196, 204));
            c.draw_circle(p(0.5, 0.5), unit * 0.2, rgb(224, 224, 230));
        }
        K::Ring | K::GemRing | K::Necklace | K::GemNecklace => {
            let necklace = matches!(kind, K::Necklace | K::GemNecklace);
            let radius = unit * if necklace { 0.32 } else { 0.2 };
            c.draw_arc_ex(p(0.5, 0.5), radius, 0.0, std::f32::consts::TAU, 20, gold)
                .width(thick * 0.7)
                .done();
            if matches!(kind, K::GemRing | K::GemNecklace) {
                c.draw_circle(
                    p(0.5, 0.5) + Vector2::new(0.0, radius),
                    unit * 0.1,
                    rgb(200, 60, 80),
                );
            }
        }
        K::Bag => {
            c.draw_circle(p(0.5, 0.6), unit * 0.3, rgb(176, 138, 88));
            c.draw_rect(boxed(0.4, 0.15, 0.2, 0.2), rgb(130, 98, 60));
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

/// A barrow rat: grey-brown body, pale belly, pink tail and ears. `frame`
/// alternates the tail and feet so it looks alive while standing.
pub fn rat(c: &mut Gd<CanvasItem>, at: Vector2, facing_right: bool, frame: u32) {
    let s = TILE;
    // Mirrors a horizontal span when the rat faces left.
    let px = |x: f32, w: f32| if facing_right { x } else { 1.0 - x - w };
    let mut block = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        c.draw_rect(part(at, s, px(x, w), y, w, h), col);
    };
    let fur = rgb(104, 92, 84);
    let dark = rgb(70, 60, 56);
    let belly = rgb(150, 138, 124);
    let pink = rgb(214, 150, 150);
    let step = frame.is_multiple_of(2);

    // Shadow on the ground.
    block(0.2, 0.82, 0.6, 0.06, Color::from_rgba8(0, 0, 0, 70));
    // Tail, flicking between two heights.
    let tail_y = if step { 0.66 } else { 0.72 };
    block(0.06, tail_y, 0.2, 0.04, pink);
    block(0.02, tail_y - 0.05, 0.06, 0.05, pink);
    // Body and haunch.
    block(0.24, 0.56, 0.4, 0.24, fur);
    block(0.2, 0.6, 0.12, 0.2, dark);
    block(0.3, 0.74, 0.3, 0.06, belly);
    // Head and snout.
    block(0.58, 0.58, 0.2, 0.18, fur);
    block(0.76, 0.66, 0.1, 0.08, belly);
    block(0.85, 0.66, 0.04, 0.04, pink);
    // Ear and eye.
    block(0.58, 0.5, 0.08, 0.1, pink);
    block(0.7, 0.62, 0.04, 0.04, rgb(20, 14, 14));
    // Feet, shuffling.
    let (front, back) = if step { (0.6, 0.28) } else { (0.56, 0.32) };
    block(front, 0.8, 0.08, 0.05, pink);
    block(back, 0.8, 0.08, 0.05, pink);
}
