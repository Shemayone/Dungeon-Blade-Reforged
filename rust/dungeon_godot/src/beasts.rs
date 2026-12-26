//! Drawing the looter's horses and mules, and the looter up on one. What
//! they do is settled in `dungeon_core::beasts`; here they go from where
//! they were to where they are, as the dog does. The pictures come from
//! `tools/art/horses.py`.

use dungeon_core::beasts::{BeastKind, Seen};
use dungeon_core::GridPos;
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Pose;
use crate::dog::{pixel, DogView};
use crate::figure;
use crate::game::{dress, Game};
use crate::paint::TILE;

/// The frames of a sheet, in the order of `POSES` in the painter: first
/// frame and how many.
const REST: (u32, u32) = (0, 4);
const GRAZE: (u32, u32) = (4, 2);
const WALK: (u32, u32) = (6, 6);
const GALLOP: (u32, u32) = (12, 6);
/// How far a beast gets with one round of its legs.
const PACE: f32 = TILE * 1.5;
const STRIDE: f32 = TILE * 2.5;
/// Between two steps that follow on each other it does not stand still.
const LINGERS: f64 = 0.12;
/// How much higher than their own feet a rider sits, and what each frame
/// adds (`lift` in the painter). Half pixels are whole ones in the picture.
const SEAT: f32 = 12.5;
const BOBS: [f32; 18] = [
    0., 0., 0., 0., 0., 0., 0., 0.5, 0., 0., 0.5, 0., 0., 0.5, 1.5, 2., 1., 0.,
];

/// One beast on its way, and how far it has come altogether.
#[derive(Default)]
struct BeastView {
    way: DogView,
    at: Option<GridPos>,
    /// The way behind it once it is where it is going.
    gone: f32,
    moved: f64,
}

impl BeastView {
    fn follow(&mut self, at: GridPos, now: f64) {
        if self.at != Some(at) {
            let from = self.way.place(now).map(|(p, _)| p);
            self.way.follow(Some(at), now);
            if let (Some(from), Some((now_at, true))) = (from, self.way.place(now)) {
                if from == now_at {
                    self.gone += (pixel(at) - from).length();
                }
            }
            self.at = Some(at);
        }
        if self.way.place(now).is_some_and(|(_, moves)| moves) {
            self.moved = now;
        }
    }

    /// The frame of a gait that takes `length` for one round.
    fn frame(&self, gait: (u32, u32), length: f32, now: f64) -> u32 {
        let left = match (self.at, self.way.place(now)) {
            (Some(to), Some((at, true))) => (pixel(to) - at).length(),
            _ => 0.,
        };
        let round = ((self.gone - left).max(0.) / length).fract();
        gait.0 + ((round * gait.1 as f32) as u32).min(gait.1 - 1)
    }
}

#[derive(Default)]
pub(crate) struct BeastViews {
    each: Vec<BeastView>,
    /// The looter's horse has its head.
    pub(crate) gallop: bool,
}

impl BeastViews {
    /// Takes up where the rules have them.
    pub(crate) fn follow(&mut self, seen: &[Seen], now: f64) {
        self.each.resize_with(seen.len(), BeastView::default);
        for (view, beast) in self.each.iter_mut().zip(seen) {
            view.follow(beast.at, now);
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
                let (at, _) = self.beasts.each.get(i)?.way.place(self.anim_time)?;
                Some((i, b, b.at, at - pixel(b.at)))
            })
            .collect()
    }

    /// The one the looter is on.
    pub(crate) fn mount(&self) -> Option<(usize, Seen)> {
        let seen = self.world.beasts_seen();
        seen.into_iter().enumerate().find(|(_, b)| b.ridden)
    }

    /// Whether the looter is on something that runs, and it does.
    pub(crate) fn gallops(&self) -> bool {
        self.runs() && self.world.can_gallop()
    }

    /// Where the looter is drawn when they sit up there.
    pub(crate) fn seat(&self) -> Vector2 {
        let up = self.mount().map_or(0., |(i, beast)| {
            SEAT + BOBS[self.beast_frame(i, beast) as usize]
        });
        Vector2::new(0., -up)
    }

    /// The frame a beast is in: a gait goes by the ground it covers, so the
    /// hooves do not slide.
    fn beast_frame(&self, i: usize, beast: Seen) -> u32 {
        let now = self.anim_time;
        let Some(view) = self.beasts.each.get(i) else {
            return REST.0;
        };
        if now - view.moved < LINGERS && view.moved > 0. {
            // Behind a gallop a mule only takes longer steps.
            return match (self.beasts.gallop, beast.kind) {
                (true, BeastKind::Horse) => view.frame(GALLOP, STRIDE, now),
                (true, BeastKind::Mule) => view.frame(WALK, STRIDE, now),
                _ => view.frame(WALK, PACE, now),
            };
        }
        // Standing they breathe, now and then an ear turns and the tail
        // goes, and those that have been left to it graze, each in its own
        // time.
        let slow = now * 0.12 + i as f64 * 0.4;
        if beast.tied && !beast.ridden && slow.fract() < 0.6 {
            return GRAZE.0 + (now * 1.6 + i as f64 * 0.7) as u32 % GRAZE.1;
        }
        let beat = (now * 1.8 + i as f64 * 1.3) as u32 % 12;
        REST.0 + if beat == 8 { REST.1 - 2 } else { beat % 2 }
    }

    pub(crate) fn art_of_beast(
        &self,
        canvas: &mut Gd<CanvasItem>,
        i: usize,
        beast: Seen,
        at: Vector2,
        right: bool,
    ) {
        let frame = self.beast_frame(i, beast);
        // Lame, it goes with a dip.
        let dips = beast.lame && frame >= WALK.0 && frame % 6 < 2;
        let at = at + Vector2::new(0., if dips { 1. } else { 0. });
        let sheet = match (beast.kind, beast.loaded) {
            (BeastKind::Horse, false) => "creatures/horse",
            (BeastKind::Horse, true) => "creatures/horse_packed",
            (BeastKind::Mule, false) => "creatures/mule",
            (BeastKind::Mule, true) => "creatures/mule_packed",
        };
        self.art.blit_large(canvas, sheet, frame, at, !right);
    }

    /// The beast, the looter down to the hips on its back, and the near leg
    /// over its side.
    pub(crate) fn draw_rider(
        &self,
        canvas: &mut Gd<CanvasItem>,
        at: Vector2,
        right: bool,
        pose: Pose,
    ) {
        let Some((i, beast)) = self.mount() else {
            return;
        };
        self.art_of_beast(canvas, i, beast, at, right);
        let look = figure::of_player(&self.world);
        let (base, layers) = dress(&self.world);
        let sheets: Vec<&str> = std::iter::once(base.as_str())
            .chain(layers.iter().map(String::as_str))
            .collect();
        let (seat, frame) = (self.seat(), (self.anim_time * 6.) as u32);
        self.art
            .player_seated(canvas, at + seat, right, frame, &sheets, pose);
        let at = at + Vector2::new(0., seat.y + SEAT);
        let (sheet, leg) = if look.starts_with(figure::MADE) {
            (format!("creatures/rider_{look}"), 0)
        } else {
            let mail = layers.iter().any(|l| l == "armour_mail");
            ("creatures/rider".to_string(), leg_of(&look, mail))
        };
        self.art.blit_large(canvas, &sheet, leg, at, !right);
    }

    pub(crate) fn draw_beasts(&self, canvas: &mut Gd<CanvasItem>, open_country: bool) {
        for (i, beast, pos, offset) in self.beasts_stand() {
            let at = pixel(pos) + offset;
            let right = self.beasts.each[i].way.right;
            self.art_of_beast(canvas, i, beast, at, right);
            if open_country {
                self.draw_leaves_over(canvas, pos, at);
            }
        }
    }

    pub(crate) fn beast_faces_right(&self, i: usize) -> bool {
        self.beasts.each.get(i).is_none_or(|v| v.way.right)
    }
}

/// The frame of `creatures/rider.png` with a painted looter's own leg (`DRESSED` in
/// the painter).
fn leg_of(look: &str, mail: bool) -> u32 {
    match look {
        "mage" => 3,
        "sorcerer" => 5,
        "necromancer" => 4,
        "knight" => 2,
        _ if mail => 2,
        "warrior" | "barbarian" => 1,
        _ => 0,
    }
}
