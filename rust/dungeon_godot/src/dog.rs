//! Drawing the looter's dog. What it does is settled in
//! `dungeon_core::dog`; here it runs from where it was to where it is.
//! The picture comes from `tools/art/dog.py`.

use dungeon_core::{dog::DogPose, GridPos};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::game::Game;
use crate::paint::TILE;

/// Seconds it takes over a tile.
const STRIDE: f64 = 0.16;
/// The frames of `creatures/dog.png`.
const BREATH: u32 = 1;
const RUNS: u32 = 2;
const SLEEPS: u32 = 3;
const NOSES: u32 = 4;

#[derive(Default)]
pub(crate) struct DogView {
    at: Option<GridPos>,
    from: Vector2,
    since: f64,
    until: f64,
    pub(crate) right: bool,
}

pub(crate) fn pixel(p: GridPos) -> Vector2 {
    Vector2::new(p.x as f32, p.y as f32) * TILE
}

impl DogView {
    /// Where it is now, and whether it is on its way there.
    pub(crate) fn place(&self, now: f64) -> Option<(Vector2, bool)> {
        let to = pixel(self.at?);
        if now >= self.until {
            return Some((to, false));
        }
        let t = ((now - self.since) / (self.until - self.since)).clamp(0., 1.);
        Some((self.from.lerp(to, t as f32), true))
    }

    /// Takes up where the rules have it.
    pub(crate) fn follow(&mut self, at: Option<GridPos>, now: f64) {
        if at == self.at {
            return;
        }
        let was = self.place(now).map(|(p, _)| p);
        let near = matches!((self.at, at), (Some(a), Some(b))
            if a.level == b.level && a.distance(b) <= 6);
        self.at = at;
        self.since = now;
        self.until = now;
        if let (true, Some(from), Some(to)) = (near, was, at) {
            let way = pixel(to) - from;
            self.from = from;
            self.until = now + STRIDE * f64::from((way.length() / TILE).clamp(1., 3.));
            if way.x.abs() > 1. {
                self.right = way.x > 0.;
            }
        }
    }
}

impl Game {
    /// The tile it is on, if it is in sight, and how far from it its
    /// picture still is.
    pub(crate) fn dog_stands(&self) -> Option<(GridPos, Vector2)> {
        let (at, _) = self.dog.place(self.anim_time)?;
        let here = self.world.player().pos.level;
        let pos = self.dog.at?;
        (pos.level == here && self.world.is_visible(pos)).then(|| (pos, at - pixel(pos)))
    }

    /// Its picture as it is now, wherever it is wanted.
    pub(crate) fn art_of_dog(&self, canvas: &mut Gd<CanvasItem>, at: Vector2) {
        let now = self.anim_time;
        let runs = self.dog.place(now).is_some_and(|(_, runs)| runs);
        let frame = match self.world.dog_pose() {
            _ if runs => RUNS,
            DogPose::Sleeps => SLEEPS,
            DogPose::Points => NOSES,
            // Now and then it has to know about something in the grass.
            DogPose::Stands if (now * 0.35) as u64 % 5 == 3 => NOSES,
            DogPose::Stands => BREATH * ((now * 3.) as u32 % 2),
        };
        // Lame, it goes with a dip.
        let dips = runs && self.world.dog_is_lame() && ((now * 9.) as u64).is_multiple_of(2);
        let at = at + Vector2::new(0., if dips { 3. } else { 0. });
        self.art
            .blit_sheet(canvas, "creatures/dog", frame, at, !self.dog.right);
    }

    pub(crate) fn draw_dog(&self, canvas: &mut Gd<CanvasItem>, open_country: bool) {
        let Some((pos, offset)) = self.dog_stands() else {
            return;
        };
        let at = pixel(pos) + offset;
        self.art_of_dog(canvas, at);
        if open_country {
            self.draw_leaves_over(canvas, pos, at);
        }
    }
}
