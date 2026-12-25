//! Draws the six households of the open country (core `homes.rs`): the
//! house, what stands about its yard, and whoever lives there, from the
//! sheets of `tools/art/homes.py` and `tools/art/homes_people.py`.

use dungeon_core::homes::{Home, HomePart, GOAT, HEN};
use dungeon_core::{GridPos, StructureKind, World};
use godot::classes::{CanvasItem, Texture2D};
use godot::prelude::*;

use crate::art::Art;
use crate::game::Game;
use crate::paint::TILE;

/// A column of `surface/homes.png`: the house by day, and lit under it.
const HOUSE: Vector2 = Vector2::new(176., 176.);
/// How far in from the left of its frame it stands.
const INSET: f32 = 8.;
/// A frame of `surface/home_things.png`.
const THING: Vector2 = Vector2::new(64., 72.);
/// The mouth of each chimney and the middle of each window, from the left
/// foot of the house.
const CHIMNEYS: [(f32, f32); 6] = [
    (129., -124.),
    (97., -92.),
    (28., -90.),
    (100., -86.),
    (31., -92.),
    (64., -84.),
];
const WINDOWS: [&[f32]; 6] = [&[21., 135.], &[99.], &[19.], &[91.], &[47.], &[89.]];

fn corner(pos: GridPos) -> Vector2 {
    Vector2::new(pos.x as f32, pos.y as f32) * TILE
}

/// The house of the ground in hand, the tile at its left foot, and whether
/// its door is under the pointer.
fn house(world: &World) -> Option<(Home, GridPos)> {
    let here = world.home_here()?;
    world.structures().find_map(|(_, s)| match s.kind {
        StructureKind::Home(HomePart::House(home)) if home == here => Some((home, s.pos)),
        _ => None,
    })
}

fn house_source(home: Home, lit: bool) -> Rect2 {
    let down = f32::from(u8::from(lit));
    Rect2::new(Vector2::new(home as u32 as f32, down) * HOUSE, HOUSE)
}

/// Where the picture of a house lies, in pixels.
fn house_place(foot: GridPos) -> Vector2 {
    corner(foot) + Vector2::new(-INSET, TILE - HOUSE.y)
}

fn thing_place(pos: GridPos) -> Vector2 {
    corner(pos) + Vector2::new((TILE - THING.x) / 2., TILE - THING.y)
}

/// The house and the yard for the map of the ground: a texture, the tiles
/// it covers and the part of the texture.
pub(crate) fn on_the_map(world: &World, art: &Art) -> Vec<(Gd<Texture2D>, Rect2, Rect2)> {
    let mut all = Vec::new();
    let Some((home, foot)) = house(world) else {
        return all;
    };
    if let Some(sheet) = art.sheet("surface/home_things") {
        for (_, s) in world.structures() {
            if let (StructureKind::Home(HomePart::Thing(n)), false) = (s.kind, s.gone) {
                let source = Rect2::new(Vector2::new(f32::from(n) * THING.x, 0.), THING);
                let on = Rect2::new(thing_place(s.pos) / TILE, THING / TILE);
                all.push((sheet.clone(), on, source));
            }
        }
    }
    if let Some(sheet) = art.sheet("surface/homes") {
        let on = Rect2::new(house_place(foot) / TILE, HOUSE / TILE);
        all.push((sheet, on, house_source(home, world.home_lit())));
    }
    all
}

/// The name of a household's sheets.
pub(crate) fn sheet_of(home: Home) -> String {
    format!("{home:?}").to_lowercase()
}

impl Game {
    /// A thing about the yard, or whoever lives there. The house itself is
    /// drawn whole by [`Game::home_house`]. False if there is no picture.
    pub(crate) fn home_piece(
        &self,
        c: &mut Gd<CanvasItem>,
        part: HomePart,
        pos: GridPos,
        hovered: bool,
        beat: u32,
    ) -> bool {
        let at = corner(pos);
        let left = self.world.player().pos.x < pos.x;
        // Each of them on a beat of their own.
        let own = beat / 2 + pos.x as u32 * 5 + pos.y as u32 * 3;
        match part {
            HomePart::House(_) | HomePart::Wall | HomePart::Door(_) => true,
            HomePart::Host(home) => {
                let near = self.world.player().pos.distance(pos) <= 2;
                let frame = if near || own % 14 < 6 {
                    (own / 3) % 2
                } else {
                    2 + (own / 2) % 2
                };
                let sheet = format!("homes/{}", sheet_of(home));
                self.art.blit_sheet(c, &sheet, frame, at, left)
            }
            HomePart::Thing(HEN) => {
                let frame = 3 + [0, 0, 2, 2, 0, 2, 1, 0][(own % 8) as usize];
                self.art
                    .blit_sheet(c, "village/fowl", frame, at, (own / 8).is_multiple_of(2))
            }
            HomePart::Thing(GOAT) => {
                let frame = [0, 2, 0, 2, 1, 0, 3, 3, 3, 0, 1, 2][(own % 12) as usize];
                self.art.blit_sheet(
                    c,
                    "surface/goat",
                    frame,
                    at,
                    (own / 12 + pos.x as u32).is_multiple_of(2),
                )
            }
            HomePart::Thing(n) => {
                let Some(sheet) = self.art.sheet("surface/home_things") else {
                    return false;
                };
                let source = Rect2::new(Vector2::new(f32::from(n) * THING.x, 0.), THING);
                let tint = if hovered {
                    Color::from_rgb(1.2, 1.17, 1.1)
                } else {
                    Color::WHITE
                };
                let on = Rect2::new(thing_place(pos), THING);
                c.draw_texture_rect_region_ex(&sheet, on, source)
                    .modulate(tint)
                    .done();
                true
            }
        }
    }

    /// The house in one piece, whichever of its tiles are in sight, with
    /// the light in its windows and the smoke of its fire.
    pub(crate) fn home_house(&self, c: &mut Gd<CanvasItem>, beat: u32) {
        let Some((home, foot)) = house(&self.world) else {
            return;
        };
        let Some(sheet) = self.art.sheet("surface/homes") else {
            return;
        };
        let (wide, high) = home.house_size();
        let around = (-1..=high)
            .flat_map(|dy| (-1..=wide).map(move |dx| foot.offset(dx, 1 - dy)))
            .filter(|p| self.world.is_visible(*p));
        let light = around.map(|p| self.world.sight().brightness(p)).max();
        let lit = self.world.home_lit();
        // The lamp at the door does not light the roof.
        let sky = f32::from(self.world.ambient_light(foot.level).min(6));
        let tone = light.map_or(0.36, |l| 1. - (6. - (l.min(6) as f32 + sky) / 2.) * 0.09);
        let on = Rect2::new(house_place(foot), HOUSE);
        c.draw_texture_rect_region_ex(&sheet, on, house_source(home, lit))
            .modulate(Color::from_rgb(tone, tone, tone.max(0.4)))
            .done();
        if light.is_none() {
            return;
        }
        let base = corner(foot) + Vector2::new(0., TILE);
        if let Some(glow) = self.art.sheet("camp/glow").filter(|_| lit) {
            for x in WINDOWS[home as usize] {
                let r = 30. + (beat % 3) as f32;
                let middle = base + Vector2::new(*x, -15.);
                let on = Rect2::new(middle - Vector2::splat(r), Vector2::splat(r * 2.));
                c.draw_texture_rect_ex(&glow, on, false)
                    .modulate(Color::from_rgba(1., 0.72, 0.36, 0.5))
                    .done();
            }
        }
        if let Some(smoke) = self.art.sheet("village/smoke") {
            let size = Vector2::new(64., 96.);
            let (x, y) = CHIMNEYS[home as usize];
            let on = Rect2::new(base + Vector2::new(x - 30., y - 92.), size);
            let frame = (beat / 2 % 8) as f32;
            let source = Rect2::new(Vector2::new(size.x * frame, 0.), size);
            let tint = Color::from_rgba(1., 1., 1., if lit { 0.35 } else { 0.8 } * tone);
            c.draw_texture_rect_region_ex(&smoke, on, source)
                .modulate(tint)
                .done();
        }
    }
}
