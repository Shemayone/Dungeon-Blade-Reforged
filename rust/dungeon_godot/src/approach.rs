//! A short, interruptible walk. Simulation time remains the player's.
use dungeon_core::{GridPos, World};
use godot::prelude::*;

#[derive(Default)]
pub(crate) struct Approach {
    route: Vec<GridPos>,
    destination: Option<(GridPos, u64)>,
    steps: f32,
}

impl Approach {
    pub fn tick(&mut self, world: &World, delta: f32, guard: bool) -> bool {
        let target = (world.player().pos, world.turn());
        if self.destination != Some(target) {
            let i = self.steps.floor() as usize;
            let Some(&from) = self.route.get(i) else {
                self.destination = Some(target);
                self.route = if guard {
                    world.guard_route()
                } else {
                    world.guide_route()
                };
                self.steps = 0.;
                return false;
            };
            self.destination = Some(target);
            // Waiting can move a passer-by, and the player can turn a
            // corner. Preserve the current stride wherever it is still clear.
            let path = if guard {
                world.guard_route_from(from)
            } else {
                world.guide_route_from(from)
            };
            if self.route[i..] != path {
                let keep_step = path.len() > 1 && self.route[i..].starts_with(&path[..2]);
                self.steps = if keep_step { self.steps.fract() } else { 0. };
                self.route = path;
            }
        }
        if self.route.is_empty() {
            return false;
        }
        // Keep the animation legible even on the first frame after loading.
        self.steps += delta.min(0.06) * 4.0;
        self.steps >= self.route.len() as f32 - 0.6
    }

    /// The two idle poses alternate on footfalls. Lift the sprite slightly
    /// mid-stride and plant it exactly on the arrival tile before speaking.
    pub fn pose(&self, tile: f32) -> Option<(Vector2, u32, bool)> {
        let end = self.route.len().checked_sub(1)?;
        let progress = self.steps.min(end as f32);
        let i = progress.floor() as usize;
        let a = self.route[i];
        let b = self.route[(i + 1).min(end)];
        let pixel = |p: GridPos| Vector2::new(p.x as f32, p.y as f32) * tile;
        let mut at = pixel(a).lerp(pixel(b), progress.fract());
        at.y -= (progress.fract() * std::f32::consts::PI).sin() * tile * 0.055;
        let left = self.route[..=(i + 1).min(end)]
            .windows(2)
            .rev()
            .find(|pair| pair[0].x != pair[1].x)
            .map_or_else(
                || self.destination.is_some_and(|(p, _)| p.x < a.x),
                |pair| pair[0].x > pair[1].x,
            );
        Some((at.round(), (i % 2) as u32, left))
    }
}
