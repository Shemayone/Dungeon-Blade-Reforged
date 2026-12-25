//! Drawing the looter's horses and mules, and the looter up on one. What
//! they do is settled in `dungeon_core::beasts`; here they go from where
//! they were to where they are, as the dog does. The pictures come from
//! `tools/art/horses.py`.

use dungeon_core::beasts::{BeastKind, Seen};
use dungeon_core::GridPos;
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::dog::{pixel, DogView};
use crate::game::Game;

/// The frames of a sheet.
const BREATH: u32 = 1;
const STRETCHED: u32 = 2;
const GATHERED: u32 = 3;
const GRAZES: u32 = 4;
/// How much higher than their own feet a rider sits.
const SEAT: f32 = 9.;

#[derive(Default)]
pub(crate) struct BeastViews(Vec<DogView>);

impl BeastViews {
    /// Takes up where the rules have them.
    pub(crate) fn follow(&mut self, seen: &[Seen], now: f64) {
        self.0.resize_with(seen.len(), DogView::default);
        for (view, beast) in self.0.iter_mut().zip(seen) {
            view.follow(Some(beast.at), now);
        }
    }
}

impl Game {
    /// Those in sight with nobody up: which, the tile, and how far from it
    /// the picture still is.
    pub(crate) fn beasts_stand(&self) -> Vec<(usize, Seen, GridPos, Vector2)> {
        let here = self.world.player().pos.level;
        let seen = self.world.beasts_seen();
        seen.into_iter()
            .enumerate()
            .filter(|(_, b)| !b.ridden && b.at.level == here && self.world.is_visible(b.at))
            .filter_map(|(i, b)| {
                let (at, _) = self.beasts.0.get(i)?.place(self.anim_time)?;
                Some((i, b, b.at, at - pixel(b.at)))
            })
            .collect()
    }

    /// The one the looter is on.
    pub(crate) fn mount(&self) -> Option<(usize, Seen)> {
        let seen = self.world.beasts_seen();
        seen.into_iter().enumerate().find(|(_, b)| b.ridden)
    }

    /// Where the looter is drawn when they sit up there.
    pub(crate) fn seat(&self) -> Vector2 {
        Vector2::new(0., if self.mount().is_some() { -SEAT } else { 0. })
    }

    pub(crate) fn art_of_beast(
        &self,
        canvas: &mut Gd<CanvasItem>,
        i: usize,
        beast: Seen,
        at: Vector2,
        right: bool,
    ) {
        let now = self.anim_time;
        let runs = self
            .beasts
            .0
            .get(i)
            .and_then(|v| v.place(now))
            .is_some_and(|(_, runs)| runs);
        // Standing they breathe, and those that have been left to it graze,
        // each in its own time.
        let slow = now * 0.12 + i as f64 * 0.4;
        let grazes = beast.tied && !beast.ridden && slow.fract() < 0.6;
        let frame = if runs {
            STRETCHED + (now * 7.) as u32 % 2
        } else if grazes {
            GRAZES
        } else {
            BREATH * ((now * 1.4 + i as f64 * 0.3) as u32 % 2)
        };
        const { assert!(GATHERED == STRETCHED + 1) };
        // Lame, it goes with a dip.
        let dips = runs && beast.lame && ((now * 7.) as u64).is_multiple_of(2);
        let at = at + Vector2::new(0., if dips { 2. } else { 0. });
        let sheet = match (beast.kind, beast.loaded) {
            (BeastKind::Horse, false) => "creatures/horse",
            (BeastKind::Horse, true) => "creatures/horse_packed",
            (BeastKind::Mule, false) => "creatures/mule",
            (BeastKind::Mule, true) => "creatures/mule_packed",
        };
        self.art.blit_sheet(canvas, sheet, frame, at, !right);
    }

    /// The beast under the looter and the leg over its side, on top of the
    /// looter.
    pub(crate) fn draw_mount(&self, canvas: &mut Gd<CanvasItem>, at: Vector2, right: bool) {
        if let Some((i, beast)) = self.mount() {
            self.art_of_beast(canvas, i, beast, at, right);
            self.art
                .blit_sheet(canvas, "creatures/rider", 0, at, !right);
        }
    }

    pub(crate) fn draw_beasts(&self, canvas: &mut Gd<CanvasItem>, open_country: bool) {
        for (i, beast, pos, offset) in self.beasts_stand() {
            let at = pixel(pos) + offset;
            let right = self.beasts.0[i].right;
            self.art_of_beast(canvas, i, beast, at, right);
            if open_country {
                self.draw_leaves_over(canvas, pos, at);
            }
        }
    }

    pub(crate) fn beast_faces_right(&self, i: usize) -> bool {
        self.beasts.0.get(i).is_none_or(|v| v.right)
    }
}
