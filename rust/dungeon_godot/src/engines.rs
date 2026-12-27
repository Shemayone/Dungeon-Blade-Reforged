//! The sunk tombs to look at: the floors that show through a chasm, the
//! ways over it, and the traps that go on working (`dungeon_core::engines`).
//! The pictures and their order are in tools/art/engines.py.
use dungeon_core::trap::TrapKind;
use dungeon_core::{GridPos, Tile, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

const SHEET: &str = "obstacles/engines";
const GROOVE: u32 = 0;
const BLADE: u32 = 1;
const PLATE: u32 = 3;
const BALL: u32 = 5;
const FACE: u32 = 9;
const VENTS: u32 = 11;
const CRACKED: u32 = 14;
const TURF: u32 = 15;
const ARROW: u32 = 17;
const LIP: u32 = 18;

/// How much of the light is gone, so many floors down.
fn gloom(floors: usize) -> f32 {
    [0.0, 0.62, 0.76, 0.86, 0.92][floors.min(4)]
}

/// Draws a chasm, or a way over one: whatever is at the bottom of it, the
/// darker the deeper, the cut face under a northern edge, and the way.
pub(crate) fn chasm(
    art: &Art,
    world: &World,
    c: &mut Gd<CanvasItem>,
    pos: GridPos,
    tile: Tile,
    at: Vector2,
) {
    let side = Rect2::new(at, Vector2::splat(TILE));
    c.draw_rect(side, Color::from_rgb(0.03, 0.025, 0.035));
    if let Some(foot) = world.floor_under(pos) {
        let below = world.levels[foot.level].tile(foot.x, foot.y);
        if let Tile::Span { plank } = below {
            way(art, world, c, foot, plank, at);
        } else if !crate::stonework::draw(art, world, c, foot, (below, false), None, at) {
            // The old style uses the same floor strips here as on the ledge.
            art.tile(c, below, false, None, at);
        }
        let dark = gloom(foot.level - pos.level);
        c.draw_rect(side, Color::from_rgba(0.02, 0.015, 0.03, dark));
    }
    let map = &world.levels[pos.level];
    let over = |p: GridPos| matches!(map.tile(p.x, p.y), Tile::Chasm | Tile::Span { .. });
    if !over(pos.offset(0, -1)) {
        art.blit_sheet(c, SHEET, LIP, at, false);
    }
    // The other edges throw a little shadow in.
    let shade = Color::from_rgba(0.0, 0.0, 0.0, 0.45);
    for (dx, dy, strip) in [
        (-1, 0, Rect2::new(at, Vector2::new(5.0, TILE))),
        (
            1,
            0,
            Rect2::new(at + Vector2::new(TILE - 3.0, 0.0), Vector2::new(3.0, TILE)),
        ),
        (
            0,
            1,
            Rect2::new(at + Vector2::new(0.0, TILE - 3.0), Vector2::new(TILE, 3.0)),
        ),
    ] {
        if !over(pos.offset(dx, dy)) {
            c.draw_rect(strip, shade);
        }
    }
    if let Tile::Span { plank } = tile {
        way(art, world, c, pos, plank, at);
    }
}

/// The way itself, along the line it runs in.
fn way(art: &Art, world: &World, c: &mut Gd<CanvasItem>, pos: GridPos, plank: bool, at: Vector2) {
    let map = &world.levels[pos.level];
    let joins = |p: GridPos| map.tile(p.x, p.y).is_walkable();
    let across = joins(pos.offset(-1, 0)) || joins(pos.offset(1, 0));
    let frame = 2 * u32::from(plank) + u32::from(!across);
    // It throws its shade on what is far below.
    let shade = if across {
        Rect2::new(at + Vector2::new(0.0, 25.0), Vector2::new(TILE, 5.0))
    } else {
        Rect2::new(at + Vector2::new(25.0, 0.0), Vector2::new(5.0, TILE))
    };
    c.draw_rect(shade, Color::from_rgba(0.0, 0.0, 0.0, 0.35));
    if !art.blit_sheet(c, "obstacles/spans", frame, at, false) {
        c.draw_rect(
            Rect2::new(at + Vector2::new(0.0, 7.0), Vector2::new(TILE, 16.0)),
            Color::from_rgba8(130, 122, 112, 255),
        );
    }
}

/// One of the engines, where its plate or its slot is. False for a trap
/// that is none.
pub(crate) fn trap(
    art: &Art,
    world: &World,
    c: &mut Gd<CanvasItem>,
    id: usize,
    at: Vector2,
    time: f64,
) -> bool {
    let trap = &world.traps()[id];
    let frame = match trap.kind {
        TrapKind::Pendulum => {
            // A blade in a way over nothing hangs in the air: no groove.
            match world.strikes_in(id) {
                Some(1) => BLADE,
                Some(3) => BLADE + 1,
                _ if world.is_span(trap.pos) => return true,
                _ => GROOVE,
            }
        }
        TrapKind::GraveFire => {
            // Its holes are three, and are drawn from the middle one.
            let lit = world.strikes_in(id) == Some(4);
            let lick = VENTS + 1 + (time * 9.0) as u32 % 2;
            for tile in world.track_of(id) {
                let there = at
                    + Vector2::new((tile.x - trap.pos.x) as f32, (tile.y - trap.pos.y) as f32)
                        * TILE;
                art.blit_sheet(c, SHEET, if lit { lick } else { VENTS }, there, false);
            }
            return true;
        }
        TrapKind::RollingStone | TrapKind::Volley | TrapKind::OilFlint => {
            PLATE + u32::from(trap.sprung)
        }
        TrapKind::Cracked => CRACKED,
        _ => return false,
    };
    art.blit_sheet(c, SHEET, frame, at, false)
}

/// What moves, over the ground and under whoever stands there: the stones
/// that roll, the faces the arrows come out of and the arrows.
pub(crate) fn moving(art: &Art, world: &World, c: &mut Gd<CanvasItem>, time: f64) {
    let here = world.player().pos;
    let spot = |p: GridPos| Vector2::new(p.x as f32, p.y as f32) * TILE;
    for (at, look, loosing) in world.stone_faces() {
        let near = at.offset(look.0, look.1);
        if at.level != here.level || !world.is_remembered(near) {
            continue;
        }
        art.blit_sheet(c, SHEET, FACE + u32::from(loosing), spot(at), false);
        if loosing && world.is_visible(near) && world.volley_flies() {
            let turn = (look.1 as f32).atan2(look.0 as f32);
            for n in 0..3 {
                let along = (time * 2.4 + f64::from(n) * 0.33).fract() as f32 * 7.0;
                let p = spot(near) + Vector2::new(look.0 as f32, look.1 as f32) * along * TILE;
                c.draw_set_transform_ex(p + Vector2::splat(TILE / 2.0))
                    .rotation(turn)
                    .done();
                art.blit_sheet(c, SHEET, ARROW, Vector2::splat(-TILE / 2.0), false);
                c.draw_set_transform(Vector2::ZERO);
            }
        }
    }
    for (_, at) in world.rolling_stones() {
        if at.level == here.level && world.is_visible(at) {
            let turn = (time * 10.0) as u32 % 4;
            art.blit_sheet(c, SHEET, BALL + turn, spot(at), false);
        }
    }
}

/// The turf over a burial nothing marks, once it has been noticed.
pub(crate) fn turf(art: &Art, c: &mut Gd<CanvasItem>, at: Vector2) {
    art.blit_sheet(c, SHEET, TURF, at, false);
}

/// The steps under it.
pub(crate) fn steps(art: &Art, c: &mut Gd<CanvasItem>, at: Vector2) -> bool {
    art.blit_sheet(c, SHEET, TURF + 1, at, false)
}
