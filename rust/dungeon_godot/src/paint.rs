//! Fallback graphics drawn from simple shapes, for things that have no
//! sprite in `art` yet. Each function
//! paints into a `size` x `size` square whose top-left corner is `at`.

use dungeon_core::tile::{WallPiece, MOUND_ENTRANCE};
use dungeon_core::{ItemKind, OpenState, Structure, StructureKind, Tile};
use godot::classes::CanvasItem;
use godot::prelude::*;

pub const TILE: f32 = 32.0;

/// How dark each tile of a stretch of open country is.
pub struct Veil {
    pub corner: (i32, i32),
    pub across: i32,
    pub dark: Vec<f32>,
}

impl Veil {
    /// The dark at the four corners of a tile, each the mean of the four
    /// tiles that meet there, so that sight ends in a soft edge.
    pub fn corners(&self, x: i32, y: i32) -> [f32; 4] {
        let at = |x: i32, y: i32| {
            let (dx, dy) = (x - self.corner.0, y - self.corner.1);
            self.dark
                .get((dy * self.across + dx) as usize)
                .copied()
                .unwrap_or(0.)
        };
        let meet = |x, y| (at(x - 1, y - 1) + at(x, y - 1) + at(x - 1, y) + at(x, y)) / 4.;
        [
            meet(x, y),
            meet(x + 1, y),
            meet(x + 1, y + 1),
            meet(x, y + 1),
        ]
    }
}

/// Lays the dark of a [`Veil`] over a tile.
pub fn veil(c: &mut Gd<CanvasItem>, at: Vector2, dark: [f32; 4]) {
    let tone = |a: f32| Color::from_rgba(0.03, 0.03, 0.06, a);
    if dark.iter().all(|a| (a - dark[0]).abs() < 0.004) {
        if dark[0] > 0.004 {
            c.draw_rect(Rect2::new(at, Vector2::splat(TILE)), tone(dark[0]));
        }
        return;
    }
    let points =
        [(0., 0.), (TILE, 0.), (TILE, TILE), (0., TILE)].map(|(x, y)| at + Vector2::new(x, y));
    c.draw_polygon(
        &PackedVector2Array::from(&points),
        &PackedColorArray::from(&dark.map(tone)),
    );
}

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
        Tile::Path => {
            c.draw_rect(full, rgb(122, 98, 66));
            c.draw_rect(part(at, s, 0.2, 0.3, 0.12, 0.08), rgb(98, 78, 52));
            c.draw_rect(part(at, s, 0.6, 0.62, 0.14, 0.08), rgb(98, 78, 52));
        }
        Tile::Boards { .. } => {
            c.draw_rect(full, rgb(36, 52, 50));
            for n in 0..4 {
                c.draw_rect(
                    part(at, s, 0.05 + 0.24 * n as f32, 0.15, 0.18, 0.7),
                    rgb(112, 97, 78),
                );
            }
        }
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
        Tile::EarthFloor => {
            c.draw_rect(full, rgb(92, 74, 54));
            c.draw_rect(part(at, s, 0.2, 0.3, 0.14, 0.08), rgb(74, 58, 42));
            c.draw_rect(part(at, s, 0.6, 0.65, 0.12, 0.08), rgb(108, 88, 64));
        }
        Tile::Pillar => {
            c.draw_rect(full, floor(0));
            pillar(c, at);
        }
        Tile::Water { deep } => {
            let blue = if deep {
                rgb(22, 40, 62)
            } else {
                rgb(52, 84, 104)
            };
            c.draw_rect(full, blue);
            c.draw_rect(part(at, s, 0.15, 0.3, 0.3, 0.06), rgb(96, 130, 150));
            c.draw_rect(part(at, s, 0.55, 0.62, 0.3, 0.06), rgb(96, 130, 150));
        }
        Tile::Chasm => c.draw_rect(full, rgb(8, 6, 10)),
        Tile::Span { plank } => {
            c.draw_rect(full, rgb(8, 6, 10));
            let way = if plank {
                rgb(140, 104, 66)
            } else {
                rgb(130, 122, 112)
            };
            c.draw_rect(part(at, s, 0.0, 0.2, 1.0, 0.5), way);
        }
        Tile::Bog { variant } => {
            c.draw_rect(full, rgb(52, 74, 58));
            let x = 0.15 + 0.3 * (variant % 2) as f32;
            c.draw_rect(part(at, s, x, 0.3, 0.4, 0.12), rgb(36, 52, 56));
            c.draw_rect(part(at, s, 0.3, 0.65, 0.35, 0.1), rgb(40, 58, 60));
        }
        Tile::Tree { .. } => {
            c.draw_rect(full, rgb(58, 112, 52));
            c.draw_rect(part(at, s, 0.42, 0.6, 0.16, 0.35), rgb(82, 58, 38));
            c.draw_rect(part(at, s, 0.15, 0.05, 0.7, 0.6), rgb(36, 72, 34));
        }
        Tile::Crag { .. } => {
            c.draw_rect(full, rgb(104, 100, 90));
            c.draw_rect(part(at, s, 0.15, 0.2, 0.4, 0.5), rgb(136, 130, 116));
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

/// A round column of drums, standing on whatever floor is drawn first.
pub fn pillar(c: &mut Gd<CanvasItem>, at: Vector2) {
    let s = TILE;
    c.draw_rect(part(at, s, 0.2, 0.78, 0.6, 0.16), rgb(40, 38, 46));
    c.draw_rect(part(at, s, 0.26, 0.1, 0.48, 0.74), rgb(150, 146, 156));
    c.draw_rect(part(at, s, 0.26, 0.1, 0.12, 0.74), rgb(178, 174, 184));
    c.draw_rect(part(at, s, 0.62, 0.1, 0.12, 0.74), rgb(112, 108, 120));
    c.draw_rect(part(at, s, 0.2, 0.04, 0.6, 0.1), rgb(168, 164, 174));
    c.draw_rect(part(at, s, 0.2, 0.74, 0.6, 0.1), rgb(128, 124, 136));
    for band in [0.32, 0.54] {
        c.draw_rect(part(at, s, 0.26, band, 0.48, 0.03), rgb(104, 100, 112));
    }
}

/// The stone that drops in the doorway of a lord's hall: down, it
/// fills the tile; heaved up, only its foot shows under the lintel.
pub fn slab(c: &mut Gd<CanvasItem>, at: Vector2, up: bool) {
    let s = TILE;
    if up {
        c.draw_rect(part(at, s, 0.04, 0.0, 0.92, 0.16), rgb(132, 128, 140));
        c.draw_rect(part(at, s, 0.04, 0.16, 0.92, 0.04), rgb(60, 56, 68));
        return;
    }
    c.draw_rect(part(at, s, 0.0, 0.0, 1.0, 1.0), rgb(30, 28, 34));
    c.draw_rect(part(at, s, 0.04, 0.02, 0.92, 0.94), rgb(132, 128, 140));
    c.draw_rect(part(at, s, 0.04, 0.02, 0.92, 0.06), rgb(164, 160, 172));
    c.draw_rect(part(at, s, 0.04, 0.86, 0.92, 0.1), rgb(92, 88, 100));
    // Tool marks, and the ring it was lowered by.
    for (x, y, w) in [(0.14, 0.24, 0.3), (0.5, 0.4, 0.34), (0.2, 0.62, 0.26)] {
        c.draw_rect(part(at, s, x, y, w, 0.03), rgb(104, 100, 112));
    }
    c.draw_rect(part(at, s, 0.42, 0.1, 0.16, 0.1), rgb(70, 60, 50));
    c.draw_rect(part(at, s, 0.46, 0.13, 0.08, 0.05), rgb(132, 128, 140));
}

/// A jar of black stone in a hollow under a lifted flag, sealed with
/// lead. Broken, it is shards and a stain.
pub fn phylactery(c: &mut Gd<CanvasItem>, at: Vector2, broken: bool) {
    let s = TILE;
    // The hollow, and the flag that lay over it leaning at its edge.
    c.draw_rect(part(at, s, 0.14, 0.2, 0.72, 0.68), rgb(18, 16, 22));
    c.draw_rect(part(at, s, 0.14, 0.2, 0.72, 0.05), rgb(70, 66, 78));
    c.draw_rect(part(at, s, 0.04, 0.06, 0.92, 0.12), rgb(112, 108, 120));
    if broken {
        c.draw_rect(part(at, s, 0.3, 0.6, 0.42, 0.2), rgb(34, 22, 40));
        for (x, y, w, h) in [
            (0.26, 0.5, 0.14, 0.1),
            (0.46, 0.44, 0.1, 0.16),
            (0.6, 0.56, 0.14, 0.08),
            (0.4, 0.7, 0.18, 0.07),
        ] {
            c.draw_rect(part(at, s, x, y, w, h), rgb(40, 38, 48));
            c.draw_rect(part(at, s, x, y, w, 0.02), rgb(86, 82, 100));
        }
        return;
    }
    // Belly, shoulder, neck, and the lead seal.
    c.draw_rect(part(at, s, 0.3, 0.42, 0.4, 0.38), rgb(26, 24, 32));
    c.draw_rect(part(at, s, 0.34, 0.36, 0.32, 0.08), rgb(34, 32, 42));
    c.draw_rect(part(at, s, 0.42, 0.28, 0.16, 0.1), rgb(30, 28, 38));
    c.draw_rect(part(at, s, 0.4, 0.24, 0.2, 0.06), rgb(128, 130, 136));
    c.draw_rect(part(at, s, 0.34, 0.46, 0.04, 0.26), rgb(64, 60, 80));
    // The cold coming off it.
    c.draw_rect(part(at, s, 0.47, 0.5, 0.06, 0.06), rgb(120, 60, 150));
}

/// A timber post wedged under a cracked lintel. It leans as the work
/// on it goes on.
pub fn ceiling_prop(c: &mut Gd<CanvasItem>, at: Vector2, worked: f32) {
    let s = TILE;
    let lean = worked * 0.12;
    // The lintel it holds, and the crack in it.
    c.draw_rect(part(at, s, 0.06, 0.02, 0.88, 0.14), rgb(120, 116, 128));
    c.draw_rect(part(at, s, 0.06, 0.14, 0.88, 0.03), rgb(70, 66, 78));
    c.draw_rect(part(at, s, 0.46, 0.02, 0.04, 0.14), rgb(28, 26, 32));
    // The post, in three lengths so that it can lean.
    for (n, y) in [0.17, 0.4, 0.63].into_iter().enumerate() {
        let x = 0.4 + lean * n as f32;
        c.draw_rect(part(at, s, x, y, 0.2, 0.24), rgb(74, 52, 34));
        c.draw_rect(part(at, s, x, y, 0.06, 0.24), rgb(104, 76, 50));
        c.draw_rect(part(at, s, x + 0.15, y, 0.05, 0.24), rgb(48, 34, 24));
    }
    // Wedges at the foot.
    c.draw_rect(
        part(at, s, 0.3 + lean * 2.0, 0.84, 0.4, 0.08),
        rgb(58, 42, 28),
    );
    c.draw_rect(part(at, s, 0.26, 0.9, 0.5, 0.05), rgb(40, 38, 46));
}

/// A high seat of stone with a worn step.
pub fn throne(c: &mut Gd<CanvasItem>, at: Vector2) {
    let s = TILE;
    let stone = rgb(132, 126, 138);
    let dark = rgb(84, 80, 92);
    c.draw_rect(part(at, s, 0.22, 0.04, 0.56, 0.5), stone);
    c.draw_rect(part(at, s, 0.28, 0.1, 0.44, 0.38), dark);
    c.draw_rect(part(at, s, 0.36, 0.0, 0.28, 0.08), rgb(164, 158, 170));
    c.draw_rect(part(at, s, 0.12, 0.44, 0.76, 0.16), stone);
    c.draw_rect(part(at, s, 0.12, 0.36, 0.12, 0.3), rgb(156, 150, 162));
    c.draw_rect(part(at, s, 0.76, 0.36, 0.12, 0.3), rgb(156, 150, 162));
    c.draw_rect(part(at, s, 0.18, 0.6, 0.64, 0.2), dark);
    c.draw_rect(part(at, s, 0.08, 0.8, 0.84, 0.14), stone);
    c.draw_rect(part(at, s, 0.34, 0.5, 0.32, 0.06), rgb(118, 44, 40));
}

/// A floor slab that has been found to sit loose.
pub fn flagstone(c: &mut Gd<CanvasItem>, at: Vector2, lifted: bool) {
    let s = TILE;
    if lifted {
        c.draw_rect(part(at, s, 0.14, 0.2, 0.72, 0.66), rgb(22, 20, 26));
        c.draw_rect(part(at, s, 0.1, 0.06, 0.72, 0.22), rgb(138, 134, 146));
        c.draw_rect(part(at, s, 0.1, 0.24, 0.72, 0.05), rgb(96, 92, 104));
    } else {
        c.draw_rect_ex(part(at, s, 0.12, 0.14, 0.76, 0.72), rgb(46, 44, 52))
            .filled(false)
            .width(2.0)
            .done();
        c.draw_rect(part(at, s, 0.44, 0.44, 0.12, 0.08), rgb(46, 44, 52));
    }
}

/// A mark at the rim of a tile for which of eight ways a statue on
/// it looks: 0 is north, and they run round by the east.
pub fn gaze(c: &mut Gd<CanvasItem>, way: u8, at: Vector2) {
    let (dx, dy) = [
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
    ][way as usize % 8];
    let s = TILE;
    let (x, y) = (0.44 + dx * 0.4, 0.44 + dy * 0.4);
    c.draw_rect(part(at, s, x - 0.02, y - 0.02, 0.16, 0.16), rgb(20, 16, 14));
    c.draw_rect(part(at, s, x, y, 0.12, 0.12), rgb(250, 215, 100));
}

/// A bronze ear the size of a shield in the wall, a bowl under it.
fn bronze_ear(c: &mut Gd<CanvasItem>, at: Vector2) {
    let s = TILE;
    let bronze = rgb(160, 112, 52);
    let dark = rgb(84, 56, 26);
    let green = rgb(80, 130, 104);
    // The rim of the ear, then its hollow and the fold inside.
    c.draw_rect(part(at, s, 0.3, 0.08, 0.42, 0.62), dark);
    c.draw_rect(part(at, s, 0.33, 0.1, 0.36, 0.56), bronze);
    c.draw_rect(part(at, s, 0.42, 0.2, 0.2, 0.34), dark);
    c.draw_rect(part(at, s, 0.48, 0.26, 0.1, 0.18), rgb(196, 150, 76));
    c.draw_rect(part(at, s, 0.36, 0.56, 0.12, 0.1), green);
    c.draw_rect(part(at, s, 0.6, 0.12, 0.08, 0.08), green);
    // The bowl cut under it.
    c.draw_rect(part(at, s, 0.24, 0.76, 0.52, 0.12), rgb(60, 58, 64));
    c.draw_rect(part(at, s, 0.3, 0.78, 0.4, 0.06), rgb(28, 26, 30));
}

/// A box of black wood bound in bronze; its lid stands up once open.
fn reliquary(c: &mut Gd<CanvasItem>, at: Vector2, open: bool) {
    let s = TILE;
    let wood = rgb(34, 28, 26);
    let bronze = rgb(160, 112, 52);
    c.draw_rect(part(at, s, 0.12, 0.42, 0.76, 0.42), wood);
    c.draw_rect(part(at, s, 0.12, 0.5, 0.76, 0.05), bronze);
    c.draw_rect(part(at, s, 0.12, 0.74, 0.76, 0.05), bronze);
    c.draw_rect(part(at, s, 0.2, 0.42, 0.06, 0.42), bronze);
    c.draw_rect(part(at, s, 0.74, 0.42, 0.06, 0.42), bronze);
    if open {
        c.draw_rect(part(at, s, 0.12, 0.12, 0.76, 0.3), rgb(54, 44, 40));
        c.draw_rect(part(at, s, 0.18, 0.44, 0.64, 0.12), rgb(14, 12, 12));
    } else {
        c.draw_rect(part(at, s, 0.1, 0.34, 0.8, 0.1), rgb(46, 38, 34));
        // The face on the lid, a finger to its lips.
        c.draw_rect(part(at, s, 0.44, 0.58, 0.12, 0.12), rgb(196, 150, 76));
        c.draw_rect(part(at, s, 0.49, 0.6, 0.02, 0.1), dark_line());
    }
}

fn dark_line() -> Color {
    rgb(30, 22, 14)
}

/// A beam on a post with a pan: level once the hall is answered.
fn scales(c: &mut Gd<CanvasItem>, at: Vector2, level: bool) {
    let s = TILE;
    let bronze = rgb(160, 112, 52);
    let stone = rgb(110, 108, 116);
    c.draw_rect(part(at, s, 0.42, 0.3, 0.16, 0.6), stone);
    c.draw_rect(part(at, s, 0.3, 0.84, 0.4, 0.1), rgb(80, 78, 86));
    let (left, right) = if level { (0.22, 0.22) } else { (0.3, 0.14) };
    c.draw_rect(part(at, s, 0.06, left, 0.44, 0.05), bronze);
    c.draw_rect(part(at, s, 0.5, right, 0.44, 0.05), bronze);
    // The pan on the left on its chains, the weight on the right.
    c.draw_rect(part(at, s, 0.1, left, 0.02, 0.24), rgb(70, 70, 76));
    c.draw_rect(part(at, s, 0.4, left, 0.02, 0.24), rgb(70, 70, 76));
    c.draw_rect(part(at, s, 0.04, left + 0.24, 0.44, 0.07), bronze);
    c.draw_rect(part(at, s, 0.8, right + 0.05, 0.1, 0.16), rgb(120, 84, 40));
}

pub fn structure(c: &mut Gd<CanvasItem>, st: &Structure, at: Vector2) {
    let s = TILE;
    let open = st.state == OpenState::Open;
    match st.kind {
        StructureKind::Throne => throne(c, at),
        StructureKind::CeilingProp => ceiling_prop(c, at, st.progress().unwrap_or(0.0)),
        StructureKind::Slab | StructureKind::VaultSeal => slab(c, at, open),
        StructureKind::VaultGate => {
            let iron = rgb(40, 40, 46);
            let top = if open { 0.2 } else { 0.95 };
            for n in 0..5 {
                c.draw_rect(part(at, s, 0.1 + n as f32 * 0.19, 0.0, 0.08, top), iron);
            }
        }
        StructureKind::Lever => {
            c.draw_rect(part(at, s, 0.36, 0.14, 0.28, 0.56), rgb(92, 92, 98));
            c.draw_rect(part(at, s, 0.47, 0.22, 0.06, 0.4), rgb(10, 10, 12));
            c.draw_rect(part(at, s, 0.5, 0.1, 0.24, 0.06), rgb(150, 110, 60));
        }
        StructureKind::PivotStatue => {
            c.draw_rect(part(at, s, 0.25, 0.7, 0.5, 0.2), rgb(70, 70, 76));
            c.draw_rect(part(at, s, 0.36, 0.2, 0.28, 0.5), rgb(130, 130, 136));
            c.draw_rect(part(at, s, 0.4, 0.08, 0.2, 0.16), rgb(150, 150, 156));
        }
        StructureKind::Mosaic => {
            for n in 0..5 {
                let f = n as f32 * 0.18;
                c.draw_rect(part(at, s, 0.08 + f, 0.08, 0.1, 0.84), rgb(150, 140, 115));
                c.draw_rect(part(at, s, 0.1 + f, 0.1 + f, 0.1, 0.1), rgb(55, 55, 60));
            }
        }
        StructureKind::Carving => {
            c.draw_rect(part(at, s, 0.2, 0.15, 0.6, 0.6), rgb(100, 100, 106));
            c.draw_rect(part(at, s, 0.36, 0.3, 0.28, 0.3), rgb(40, 40, 46));
        }
        StructureKind::Phylactery => phylactery(c, at, open),
        StructureKind::BronzeEar => bronze_ear(c, at),
        StructureKind::Reliquary => reliquary(c, at, open),
        StructureKind::Scales => scales(c, at, open),
        StructureKind::Flagstone => flagstone(c, at, open),
        StructureKind::SecretDoor => {
            c.draw_rect(part(at, s, 0.0, 0.0, 1.0, 1.0), rgb(52, 50, 58));
            c.draw_rect(part(at, s, 0.0, 0.35, 1.0, 0.3), rgb(120, 116, 128));
        }
        StructureKind::Fresco => {
            c.draw_rect(part(at, s, 0.1, 0.2, 0.8, 0.6), rgb(150, 96, 70));
            c.draw_rect(part(at, s, 0.2, 0.3, 0.2, 0.4), rgb(196, 168, 96));
            c.draw_rect(part(at, s, 0.55, 0.35, 0.25, 0.3), rgb(70, 96, 120));
        }
        StructureKind::Tablet => {
            c.draw_rect(part(at, s, 0.15, 0.2, 0.7, 0.6), rgb(140, 136, 146));
            for row in 0..3 {
                c.draw_rect(
                    part(at, s, 0.22, 0.3 + 0.14 * row as f32, 0.56, 0.05),
                    rgb(70, 66, 78),
                );
            }
        }
        StructureKind::Brazier => {
            c.draw_rect(part(at, s, 0.46, 0.5, 0.08, 0.4), rgb(70, 62, 56));
            c.draw_rect(part(at, s, 0.25, 0.36, 0.5, 0.16), rgb(96, 84, 72));
            c.draw_rect(part(at, s, 0.3, 0.84, 0.4, 0.08), rgb(70, 62, 56));
        }
        StructureKind::Dressing(_) => {
            c.draw_rect(part(at, s, 0.25, 0.6, 0.5, 0.2), rgb(190, 184, 166));
            c.draw_rect(part(at, s, 0.35, 0.48, 0.2, 0.14), rgb(206, 200, 182));
        }
        StructureKind::Scenery(_) | StructureKind::Landmark(_) | StructureKind::MarkerStones => {
            c.draw_rect(part(at, s, 0.3, 0.15, 0.4, 0.75), rgb(128, 126, 122));
            c.draw_rect(part(at, s, 0.3, 0.15, 0.12, 0.75), rgb(156, 154, 150));
        }
        StructureKind::CampFolk(_)
        | StructureKind::OldHand(_)
        | StructureKind::Dweller(_)
        | StructureKind::Fallen(_)
        | StructureKind::Sought(_) => player(c, at, true),
        StructureKind::Carcass(_) => {
            c.draw_rect(part(at, s, 0.15, 0.55, 0.7, 0.3), rgb(120, 82, 50));
            c.draw_rect(part(at, s, 0.7, 0.62, 0.2, 0.16), rgb(150, 106, 66));
        }
        StructureKind::Building(_) | StructureKind::BuildingPart => {
            c.draw_rect(part(at, s, 0.0, 0.0, 1.0, 1.0), rgb(110, 82, 52));
            c.draw_rect(part(at, s, 0.08, 0.08, 0.84, 0.84), rgb(142, 108, 70));
        }
        StructureKind::Bridal(_) => {
            c.draw_rect(part(at, s, 0.05, 0.3, 0.9, 0.55), rgb(98, 98, 100));
            c.draw_rect(part(at, s, 0.15, 0.38, 0.7, 0.2), rgb(146, 146, 148));
        }
        StructureKind::Raised(_)
        | StructureKind::Spot(_)
        | StructureKind::Home(_)
        | StructureKind::Prop(_) => {
            c.draw_rect(part(at, s, 0.2, 0.3, 0.6, 0.6), rgb(120, 90, 56));
        }
        StructureKind::Signpost => {
            c.draw_rect(part(at, s, 0.45, 0.2, 0.1, 0.75), rgb(110, 82, 52));
            c.draw_rect(part(at, s, 0.2, 0.25, 0.6, 0.18), rgb(150, 116, 74));
        }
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
        StructureKind::DeepSeal => {
            let stone = if open {
                rgb(40, 40, 46)
            } else {
                rgb(30, 28, 34)
            };
            c.draw_rect(part(at, s, 0.08, 0.1, 0.84, 0.8), stone);
            c.draw_circle(
                Vector2::new(at.x + s * 0.5, at.y + s * 0.5),
                s * 0.25,
                rgb(120, 25, 26),
            );
        }
        StructureKind::MarkedPillar => {
            let h = if open { 0.35 } else { 0.8 };
            c.draw_rect(part(at, s, 0.3, 0.9 - h, 0.4, h), rgb(110, 110, 118));
            c.draw_rect(part(at, s, 0.3, 0.9 - h * 0.6, 0.4, 0.08), rgb(140, 30, 30));
        }
        StructureKind::Chains => {
            let iron = if open {
                rgb(70, 64, 60)
            } else {
                rgb(96, 92, 88)
            };
            c.draw_circle(
                Vector2::new(at.x + s * 0.5, at.y + s * 0.15),
                s * 0.08,
                iron,
            );
            c.draw_rect(part(at, s, 0.48, 0.15, 0.04, 0.3), iron);
        }
        StructureKind::RiteAnchor => {
            let cord = if open {
                rgb(30, 28, 30)
            } else {
                rgb(140, 30, 30)
            };
            c.draw_circle(Vector2::new(at.x + s * 0.5, at.y + s * 0.62), s * 0.3, cord);
            c.draw_rect(part(at, s, 0.45, 0.2, 0.1, 0.5), rgb(60, 60, 66));
        }
        StructureKind::KeepersSeal => {
            c.draw_circle(
                Vector2::new(at.x + s * 0.5, at.y + s * 0.5),
                s * 0.4,
                rgb(120, 122, 128),
            );
            c.draw_rect(part(at, s, 0.3, 0.5, 0.4, 0.06), rgb(50, 52, 58));
        }
        StructureKind::Capstone | StructureKind::BrickedWall | StructureKind::Rubble => {
            if !open {
                c.draw_rect(part(at, s, 0.05, 0.1, 0.9, 0.85), rgb(120, 116, 108));
                c.draw_rect(part(at, s, 0.15, 0.2, 0.7, 0.2), rgb(150, 146, 138));
                c.draw_rect(part(at, s, 0.15, 0.55, 0.7, 0.2), rgb(96, 92, 86));
            }
        }
        StructureKind::BuriedEntrance => {
            if !open {
                c.draw_rect(part(at, s, 0.05, 0.3, 0.9, 0.65), rgb(96, 72, 44));
                c.draw_rect(part(at, s, 0.2, 0.2, 0.6, 0.2), rgb(84, 110, 54));
            }
        }
        StructureKind::Portcullis => {
            let iron = rgb(70, 72, 78);
            let top = if open { 0.2 } else { 0.95 };
            for n in 0..5 {
                c.draw_rect(part(at, s, 0.1 + n as f32 * 0.19, 0.0, 0.06, top), iron);
            }
            c.draw_rect(part(at, s, 0.05, 0.0, 0.9, 0.08), iron);
        }
        StructureKind::Shaft => {
            c.draw_rect(part(at, s, 0.15, 0.15, 0.7, 0.7), rgb(8, 8, 10));
            if st.rope.is_some() {
                c.draw_rect(part(at, s, 0.47, 0.0, 0.06, 0.6), rgb(190, 160, 110));
            }
        }
        StructureKind::ShaftFoot => {}
        StructureKind::Urn => {
            c.draw_circle(at + Vector2::new(0.5, 0.6) * s, 0.26 * s, rgb(150, 96, 62));
            c.draw_rect(part(at, s, 0.38, 0.18, 0.24, 0.2), rgb(126, 80, 52));
        }
        StructureKind::Coffin => {
            c.draw_rect(part(at, s, 0.12, 0.3, 0.76, 0.42), rgb(104, 86, 66));
            if !open {
                c.draw_rect(part(at, s, 0.16, 0.34, 0.68, 0.34), rgb(128, 106, 80));
            }
        }
        StructureKind::PitGrave => {
            c.draw_circle(
                at + Vector2::new(0.5, 0.55) * s,
                0.4 * s,
                rgb(130, 118, 100),
            );
            let fill = if open {
                rgb(24, 20, 18)
            } else {
                rgb(92, 72, 54)
            };
            c.draw_circle(at + Vector2::new(0.5, 0.55) * s, 0.3 * s, fill);
        }
        StructureKind::Niche => {
            c.draw_rect(part(at, s, 0.2, 0.1, 0.6, 0.5), rgb(20, 18, 18));
            c.draw_rect(part(at, s, 0.2, 0.55, 0.6, 0.08), rgb(120, 116, 108));
        }
        StructureKind::Altar | StructureKind::OfferingTable | StructureKind::Plinth => {
            let wide = if st.kind == StructureKind::Plinth {
                0.4
            } else {
                0.8
            };
            c.draw_rect(
                part(at, s, (1.0 - wide) / 2.0, 0.4, wide, 0.45),
                rgb(132, 128, 120),
            );
            c.draw_rect(
                part(at, s, (1.0 - wide) / 2.0 - 0.04, 0.34, wide + 0.08, 0.1),
                rgb(160, 156, 146),
            );
        }
        StructureKind::Remains | StructureKind::DeadLooter => {
            let bone = rgb(206, 198, 176);
            c.draw_circle(at + Vector2::new(0.3, 0.5) * s, 0.1 * s, bone);
            c.draw_rect(part(at, s, 0.4, 0.46, 0.4, 0.08), bone);
            if st.kind == StructureKind::DeadLooter {
                c.draw_rect(part(at, s, 0.5, 0.56, 0.26, 0.2), rgb(120, 84, 50));
            }
        }
        StructureKind::DiggersTip(_) => {
            let wood = rgb(130, 85, 45);
            c.draw_rect(part(at, s, 0.47, 0.5, 0.06, 0.42), wood);
            c.draw_rect(part(at, s, 0.2, 0.2, 0.6, 0.32), wood);
            c.draw_rect(part(at, s, 0.26, 0.3, 0.46, 0.04), rgb(235, 228, 205));
            c.draw_rect(part(at, s, 0.26, 0.38, 0.4, 0.04), rgb(235, 228, 205));
        }
        StructureKind::Grave => {
            let stone = rgb(130, 130, 135);
            c.draw_rect(part(at, s, 0.18, 0.2, 0.18, 0.4), stone);
            for (x, w) in [(0.1, 0.3), (0.38, 0.28), (0.62, 0.28)] {
                c.draw_rect(part(at, s, x, 0.55, w, 0.16), stone);
            }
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
        K::Sword
        | K::DungeonBlade
        | K::HungryBlade
        | K::SpeakingBlade
        | K::TwoHandedSword
        | K::ShortSword
        | K::LongSword
        | K::Falchion
        | K::Estoc
        | K::GreatSword
        | K::Dagger
        | K::Knife => {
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
        | K::OldStandfast
        | K::Axe
        | K::Handaxe
        | K::TwoHandedAxe
        | K::Mace
        | K::TwoHandedMace
        | K::Pickaxe
        | K::Pike
        | K::Halberd
        | K::Javelin
        | K::WarHammer
        | K::Flail
        | K::Quarterstaff
        | K::Shovel => {
            c.draw_line_ex(p(0.5, 0.12), p(0.5, 0.94), wood)
                .width(thick)
                .done();
            match kind {
                K::Quarterstaff => {}
                K::Spear | K::OldStandfast | K::Pike | K::Javelin => c
                    .draw_line_ex(p(0.5, 0.02), p(0.5, 0.2), steel)
                    .width(thick * 1.6)
                    .done(),
                K::Mace | K::TwoHandedMace | K::Flail => {
                    c.draw_circle(p(0.5, 0.14), unit * 0.2, steel)
                }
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
        K::Rope | K::PartedRope => {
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
        K::Bandage => {
            // A roll of linen with a loose tail.
            c.draw_rect(boxed(0.24, 0.3, 0.44, 0.4), linen);
            c.draw_rect(boxed(0.24, 0.3, 0.1, 0.4), rgb(180, 170, 144));
            c.draw_rect(boxed(0.42, 0.3, 0.04, 0.4), rgb(180, 170, 144));
            c.draw_rect(boxed(0.6, 0.6, 0.24, 0.1), linen);
        }
        K::Sling => {
            c.draw_line_ex(p(0.5, 0.92), p(0.25, 0.3), leather)
                .width(1.5)
                .done();
            c.draw_line_ex(p(0.5, 0.92), p(0.75, 0.3), leather)
                .width(1.5)
                .done();
            c.draw_rect(boxed(0.25, 0.2, 0.5, 0.14), leather);
        }
        K::SlingStones => {
            for (x, y) in [(0.3, 0.35), (0.65, 0.45), (0.42, 0.7)] {
                c.draw_circle(p(x, y), unit * 0.13, mail);
            }
        }
        K::Arrows | K::Bolts => {
            // Three shafts with fletching at the top and heads below.
            for x in [0.34, 0.5, 0.66] {
                c.draw_line_ex(p(x, 0.14), p(x, 0.84), wood)
                    .width((thick * 0.5).max(1.0))
                    .done();
                c.draw_rect(boxed(x - 0.05, 0.1, 0.1, 0.14), rgb(196, 60, 52));
                c.draw_rect(boxed(x - 0.04, 0.8, 0.08, 0.1), steel);
            }
        }
        K::Bow | K::HornBow | K::LongBow | K::Crossbow | K::HandCrossbow | K::HeavyCrossbow => {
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
        K::Scroll | K::SpellScroll => {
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
        K::ChainmailCoat
        | K::MailHauberk
        | K::ScaleCoat
        | K::Breastplate
        | K::Cuirass
        | K::LeatherCoat
        | K::StuddedCoat
        | K::HideVest
        | K::PaddedJack
        | K::WoolTunic
        | K::Robe
        | K::WoolCloak
        | K::DarkCloak
        | K::FurCloak
        | K::Surcoat
        | K::LinenTunic => {
            let col = match kind {
                K::Cuirass => gold,
                kind if kind.is_metal_armour() => mail,
                K::LeatherCoat | K::StuddedCoat | K::HideVest | K::FurCloak => leather,
                _ => linen,
            };
            c.draw_rect(boxed(0.25, 0.15, 0.5, 0.7), col);
            c.draw_rect(boxed(0.08, 0.15, 0.84, 0.22), col);
            c.draw_rect(boxed(0.4, 0.15, 0.2, 0.1), rgb(60, 62, 70));
        }
        K::ChainmailCoif
        | K::Skullcap
        | K::NasalHelm
        | K::HornedHelm
        | K::CrestedHelm
        | K::GreatHelm
        | K::FeltHat
        | K::WoolHood
        | K::WolfHood
        | K::LeatherBracers
        | K::Armguards
        | K::MailMittens
        | K::Gauntlets
        | K::LeatherCap => {
            let col = if kind.is_metal_armour() {
                mail
            } else {
                leather
            };
            c.draw_circle(p(0.5, 0.5), unit * 0.3, col);
            c.draw_rect(boxed(0.2, 0.5, 0.6, 0.3), col);
        }
        K::ChainmailLegs
        | K::Greaves
        | K::LegPlates
        | K::WoolTrousers
        | K::HideKilt
        | K::LeatherLegs => {
            let col = if kind.is_metal_armour() {
                mail
            } else {
                leather
            };
            c.draw_rect(boxed(0.2, 0.1, 0.6, 0.25), col);
            c.draw_rect(boxed(0.2, 0.1, 0.25, 0.8), col);
            c.draw_rect(boxed(0.55, 0.1, 0.25, 0.8), col);
        }
        K::LeatherBoots | K::FurBoots | K::NailedBoots | K::LinenBoots | K::Sandals => {
            let col = match kind {
                K::LeatherBoots | K::FurBoots | K::NailedBoots => leather,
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
        K::Bag | K::Sack | K::Pack => {
            c.draw_circle(p(0.5, 0.6), unit * 0.3, rgb(176, 138, 88));
            c.draw_rect(boxed(0.4, 0.15, 0.2, 0.2), rgb(130, 98, 60));
        }
        // Fired clay: a belly and a neck.
        K::Letter => {
            c.draw_rect(boxed(0.16, 0.24, 0.68, 0.52), rgb(220, 200, 150));
            c.draw_circle(p(0.5, 0.5), unit * 0.1, rgb(185, 40, 35));
        }
        K::SealStone => {
            c.draw_circle(p(0.5, 0.5), unit * 0.34, rgb(120, 122, 128));
            c.draw_rect(boxed(0.32, 0.5, 0.36, 0.06), rgb(50, 52, 58));
        }
        K::Urn
        | K::Bowl
        | K::OrganJar
        | K::BlackJar
        | K::LiddedJar
        | K::GraveLamp
        | K::PerfumeBottle
        | K::ToyHorse => {
            c.draw_circle(p(0.5, 0.6), unit * 0.3, rgb(150, 96, 62));
            c.draw_rect(boxed(0.38, 0.14, 0.24, 0.22), rgb(126, 80, 52));
        }
        // Worked metal a hand can close on.
        K::Torc
        | K::Brooch
        | K::ArmRing
        | K::Earrings
        | K::Earring
        | K::Hairpin
        | K::Circlet
        | K::BeltBuckle
        | K::CloakChain
        | K::SealRing
        | K::WideCuff
        | K::Anklet
        | K::CollarPlate
        | K::ScabbardFittings
        | K::AmberBeads
        | K::GlassBeads
        | K::OtterClasp
        | K::HearthRing => {
            c.draw_arc_ex(p(0.5, 0.5), unit * 0.24, 0.6, 5.7, 16, gold)
                .width(thick)
                .done();
        }
        K::Goblet
        | K::BurialCup
        | K::DrinkingHorn
        | K::Figurine
        | K::BurialMask
        | K::SmallGod
        | K::CandleHolder
        | K::IncenseBurner
        | K::HandBell
        | K::BronzeMirror
        | K::LampbearersHelm
        | K::MournersHood
        | K::CrownOfTheLowDoor
        | K::TitheScales
        | K::GravewifesThimble
        | K::QuietHand => {
            c.draw_rect(boxed(0.3, 0.16, 0.4, 0.5), gold);
            c.draw_rect(boxed(0.44, 0.66, 0.12, 0.2), gold);
        }
        K::Testament
        | K::BonePendant
        | K::BoneComb
        | K::IvoryComb
        | K::BoneDice
        | K::GamingPieces
        | K::GamingSet
        | K::FamilyPapers
        | K::GraveCloth
        | K::IvoryBox
        | K::ReedWhistle
        | K::SmithKingsNail
        | K::ReckonersTally
        | K::ArcaneSpellbook
        | K::BloodSpellbook
        | K::NecromancySpellbook => {
            c.draw_rect(boxed(0.2, 0.24, 0.6, 0.52), rgb(170, 132, 96));
            c.draw_circle(p(0.5, 0.5), unit * 0.08, rgb(150, 40, 36));
        }
        // Small kit: a wrapped bundle.
        K::Chalk
        | K::Spikes
        | K::Lockpicks
        | K::Key
        | K::AlarmLine
        | K::CrossbowWorks
        | K::Rations
        | K::Waterskin
        | K::WoodenMug
        | K::BeerSkin
        | K::BloodSkin
        | K::FoulSkin
        | K::HealingDraught
        | K::Antidote
        | K::BogHerbs
        | K::Woundwort
        | K::Vervain
        | K::Monkshood
        | K::PineResin
        | K::WoundSalve
        | K::CalmingDraught
        | K::SpiderGland
        | K::GraveMold
        | K::Plank
        | K::BurialCloth
        | K::BrideBones
        | K::Bones
        | K::WrappedBody
        | K::GateLetter
        | K::CastleKey
        | K::RawMeat
        | K::RoastMeat
        | K::Firewood
        | K::Stake
        | K::Berries
        | K::Mushrooms
        | K::FieldGreens
        | K::RawFish
        | K::RoastFish
        | K::SmokedMeat
        | K::Honeycomb
        | K::FishingRod
        | K::DeerHide
        | K::BoarHide
        | K::FoxPelt
        | K::RabbitSkin
        | K::ElkHide
        | K::Fleece
        | K::WolfPelt
        | K::BearPelt
        | K::Feathers
        | K::Snare
        | K::WithyTrap
        | K::FurBlanket
        | K::BladePiece
        | K::Salt
        | K::Wax
        | K::SmallPot
        | K::BrightOil
        | K::SmokePot
        | K::Vial
        | K::PotionFlask
        | K::EmptyVial
        | K::SmellingSalts
        | K::Splint
        | K::Whetstone
        | K::Caltrops
        | K::WatchCandle
        | K::ClatterPot
        | K::Grease
        | K::ChalkDust
        | K::GhostSalt
        | K::FlaskOfSpirits
        | K::WeakVenom
        | K::StrongVenom
        | K::SleepDust
        | K::ProbingPole
        | K::Grapnel
        | K::BlockAndTackle
        | K::HandMirror
        | K::CagedFinch
        | K::FirePot => {
            c.draw_rect(boxed(0.26, 0.3, 0.48, 0.4), leather);
            c.draw_rect(boxed(0.26, 0.46, 0.48, 0.06), linen);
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

/// A pack of barrow rats: three of them, each on its own step.
pub fn rat_pack(c: &mut Gd<CanvasItem>, at: Vector2, facing_right: bool, frame: u32) {
    let s = TILE;
    // Two smaller rats behind, drawn as low shapes, and one in front.
    for (dx, dy, n) in [(-0.18, -0.34, 1u32), (0.2, -0.22, 2)] {
        let o = at + Vector2::new(dx, dy) * s;
        let up = if (frame + n).is_multiple_of(2) {
            0.0
        } else {
            0.03
        };
        c.draw_rect(part(o, s, 0.3, 0.62 - up, 0.34, 0.18), rgb(86, 76, 70));
        let head = if facing_right { 0.6 } else { 0.22 };
        c.draw_rect(part(o, s, head, 0.64 - up, 0.14, 0.13), rgb(96, 84, 78));
        let tail = if facing_right { 0.16 } else { 0.64 };
        c.draw_rect(part(o, s, tail, 0.7 - up, 0.16, 0.03), rgb(200, 140, 140));
    }
    rat(c, at, facing_right, frame);
}

/// Bones that stand: a skull, a spine and ribs, long arms and a notched
/// blade. Lying dormant it is a heap with the skull on top.
pub fn bone_walker(
    c: &mut Gd<CanvasItem>,
    at: Vector2,
    facing_right: bool,
    frame: u32,
    dormant: bool,
) {
    let s = TILE;
    let px = |x: f32, w: f32| if facing_right { x } else { 1.0 - x - w };
    let mut block = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        c.draw_rect(part(at, s, px(x, w), y, w, h), col);
    };
    let bone = rgb(214, 204, 178);
    let shade = rgb(150, 140, 118);
    let dark = rgb(24, 18, 16);
    block(0.18, 0.88, 0.64, 0.06, Color::from_rgba8(0, 0, 0, 80));
    if dormant {
        // A heap of long bones with the skull resting on it.
        block(0.2, 0.74, 0.6, 0.08, shade);
        block(0.26, 0.68, 0.5, 0.06, bone);
        block(0.16, 0.8, 0.5, 0.05, bone);
        block(0.42, 0.52, 0.22, 0.18, bone);
        block(0.46, 0.58, 0.05, 0.05, dark);
        block(0.55, 0.58, 0.05, 0.05, dark);
        return;
    }
    let sway = if frame.is_multiple_of(2) { 0.0 } else { 0.02 };
    // Legs.
    block(0.36, 0.64, 0.06, 0.26, bone);
    block(0.56, 0.64, 0.06, 0.26, bone);
    block(0.32, 0.88, 0.12, 0.04, shade);
    block(0.54, 0.88, 0.12, 0.04, shade);
    // Hips, spine and ribs.
    block(0.34, 0.6, 0.3, 0.06, shade);
    block(0.47, 0.32, 0.05, 0.3, bone);
    for i in 0..3 {
        block(0.34, 0.36 + i as f32 * 0.08, 0.3, 0.04, bone);
    }
    // Arms; the forward one holds a notched blade.
    block(0.26, 0.34 + sway, 0.06, 0.26, bone);
    block(0.66, 0.34 - sway, 0.06, 0.2, bone);
    block(0.7, 0.5 - sway, 0.14, 0.05, bone);
    block(0.82, 0.2 - sway, 0.05, 0.34, rgb(120, 124, 128));
    block(0.8, 0.5 - sway, 0.09, 0.04, rgb(90, 70, 40));
    // Skull, with a cold light in the sockets.
    block(0.38, 0.1 + sway, 0.24, 0.2, bone);
    block(0.42, 0.28 + sway, 0.16, 0.05, shade);
    block(0.43, 0.17 + sway, 0.06, 0.06, dark);
    block(0.54, 0.17 + sway, 0.06, 0.06, dark);
    block(0.45, 0.19 + sway, 0.02, 0.02, rgb(120, 220, 210));
    block(0.56, 0.19 + sway, 0.02, 0.02, rgb(120, 220, 210));
}

/// Grave mold: a scatter of bright spots over the goods it grows on.
pub fn mold(c: &mut Gd<CanvasItem>, at: Vector2) {
    let s = TILE;
    for (x, y, w) in [
        (0.22, 0.30, 0.16),
        (0.52, 0.22, 0.12),
        (0.40, 0.50, 0.20),
        (0.66, 0.56, 0.12),
        (0.26, 0.66, 0.10),
    ] {
        c.draw_rect(part(at, s, x, y, w, w), rgb(214, 226, 92));
    }
}

/// A bloated corpse: wide, grey-green, arms held out to take hold.
pub fn shambler(c: &mut Gd<CanvasItem>, at: Vector2, facing_right: bool, frame: u32) {
    let s = TILE;
    let px = |x: f32, w: f32| if facing_right { x } else { 1.0 - x - w };
    let mut block = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        c.draw_rect(part(at, s, px(x, w), y, w, h), col);
    };
    let flesh = rgb(112, 128, 104);
    let dark = rgb(74, 88, 72);
    let rot = rgb(92, 70, 76);
    let rag = rgb(70, 60, 48);
    let lurch = if frame.is_multiple_of(2) { 0.0 } else { 0.03 };
    block(0.14, 0.88, 0.72, 0.07, Color::from_rgba8(0, 0, 0, 90));
    // Legs, one dragging.
    block(0.3, 0.68, 0.14, 0.22, dark);
    block(0.54, 0.7 + lurch, 0.14, 0.2 - lurch, dark);
    // Swollen body in rags.
    block(0.22, 0.3, 0.56, 0.42, flesh);
    block(0.18, 0.4, 0.64, 0.24, flesh);
    block(0.22, 0.56, 0.56, 0.16, rag);
    block(0.4, 0.42, 0.12, 0.1, rot);
    block(0.6, 0.34, 0.08, 0.06, rot);
    // Arms out in front.
    block(0.7, 0.36 - lurch, 0.24, 0.1, flesh);
    block(0.66, 0.5 + lurch, 0.24, 0.1, dark);
    block(0.9, 0.34 - lurch, 0.06, 0.14, rot);
    block(0.88, 0.5 + lurch, 0.06, 0.12, rot);
    // Head sunk between the shoulders.
    block(0.4, 0.14, 0.26, 0.2, flesh);
    block(0.4, 0.14, 0.26, 0.05, rag);
    block(0.52, 0.22, 0.05, 0.04, rgb(210, 200, 150));
    block(0.6, 0.22, 0.04, 0.04, rgb(20, 16, 14));
    block(0.5, 0.29, 0.14, 0.03, rgb(30, 20, 20));
}

/// The ghost that follows, where its sprite is missing: a pale hooded
/// shape with nothing where the face would be.
pub fn ghost(c: &mut Gd<CanvasItem>, at: Vector2, alpha: f32) {
    let pale = Color::from_rgba(0.75, 0.9, 0.86, alpha);
    c.draw_rect(
        Rect2::new(at + Vector2::new(11.0, 12.0), Vector2::new(10.0, 16.0)),
        pale,
    );
    c.draw_circle(at + Vector2::new(16.0, 10.0), 5.0, pale);
    c.draw_circle(
        at + Vector2::new(16.0, 10.0),
        2.5,
        Color::from_rgba(0.02, 0.03, 0.05, alpha),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_ends_softly_and_both_sides_of_an_edge_agree() {
        // Three across, two down, dark on the right.
        let veil = Veil {
            corner: (4, 7),
            across: 3,
            dark: vec![0., 0., 0.4, 0., 0., 0.4],
        };
        let (left, right) = (veil.corners(5, 8), veil.corners(6, 8));
        assert!((left[0] - 0.).abs() < 1e-6);
        assert!((left[1] - 0.2).abs() < 1e-6, "{left:?}");
        assert_eq!(left[1], right[0], "they share the corner");
    }
}
