//! The camp is drawn on the same square grid as its terrain and people.
use crate::{
    art::{background_slug, Art, Pose},
    paint::TILE,
};
use dungeon_core::{
    camp_walkers::Activity,
    data::data,
    light::{day_phase, DayPhase},
    settlement::{Plot, Site},
    GridPos, World,
};
use godot::{classes::CanvasItem, prelude::*};

fn at(x: i32, y: i32) -> Vector2 {
    Vector2::new(x as f32, y as f32) * TILE
}

fn sheet(plot: &Plot, world: &World, open: bool) -> (&'static str, usize) {
    use Site::*;
    let stage = world.construction(plot.site) as usize;
    let side = usize::from(open);
    let fabric = 2 * plot.dye as usize + side;
    let works = 2 * stage + side;
    match plot.site {
        Fly => ("camp/fly", fabric),
        Bunk | Home => ("camp/bunk", fabric),
        Pair => ("camp/pair", fabric),
        Crew | Keepers => ("camp/crew", fabric),
        Buyer => ("camp/buyer", side),
        Smith => ("camp/smith", works),
        Healer => ("camp/healer", works),
        Inn => ("camp/inn", works),
        Lodge => ("camp/lodge", works),
        Shop => ("camp/shop", stage),
        Wagon => ("camp/wagon", 0),
        Hut => ("camp/hut", 0),
        Post => ("camp/post", 0),
        // No house of the village stands in the camp.
        Barn | Longhouse | Cottage | Croft | Forge | Tavern => {
            crate::village::house(plot).map_or(("", 0), |(path, look)| (path, 2 * look + side))
        }
    }
}

impl Art {
    pub(crate) fn camp_ground(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        p: GridPos,
        origin: Vector2,
    ) -> bool {
        let variant =
            ((p.x * 71 + p.y * 131 + p.x * p.y * 13) as u32).wrapping_mul(2654435761) >> 8;
        let (sheet, frame) = if world.camp_tile(p) == Some(',') {
            let mut mask = 0;
            for (i, (x, y)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                if world.camp_tile(p.offset(x, y)) == Some(',') {
                    mask |= 1 << i
                }
            }
            ("camp/path", mask + 16 * (variant % 4))
        } else {
            ("camp/grass", variant % 24)
        };
        self.blit_sheet(c, sheet, frame, origin, false)
    }

    pub(crate) fn walkers(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: (i32, i32, i32, i32),
    ) {
        let (x0, y0, x1, y1) = bounds;
        for (i, walker) in world.walkers().into_iter().enumerate() {
            let p = walker.pos;
            if !(x0..x1).contains(&p.x) || !(y0..y1).contains(&p.y) || !world.is_visible(p) {
                continue;
            }
            let frame = beat.wrapping_add(i as u32);
            if walker.activity == Activity::Walking {
                self.player(
                    c,
                    at(p.x, p.y),
                    walker.facing_right,
                    frame,
                    Some(&background_slug(walker.background)),
                    Pose::Idle,
                );
            } else {
                let pair = if walker.activity == Activity::Mug {
                    0
                } else {
                    2
                };
                self.blit_sheet(
                    c,
                    "camp/customers",
                    walker.background as u32 * 6 + pair + (frame / 3) % 2,
                    at(p.x, p.y),
                    !walker.facing_right,
                );
            }
        }
        if world.at_camp() {
            for sleeper in world.camp_sleepers() {
                let p = sleeper.pos;
                let frame = beat.wrapping_add(sleeper.route as u32);
                self.blit_sheet(
                    c,
                    "camp/customers",
                    sleeper.background as u32 * 6 + 4 + (frame / 4) % 2,
                    at(p.x, p.y),
                    false,
                );
            }
        }
    }

    pub(crate) fn camp_glow(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: (i32, i32, i32, i32),
    ) {
        let Some(light) = self.sheet("camp/glow") else {
            return;
        };
        let (a, b, u, v) = bounds;
        let level = world.player().pos.level;
        let dim = matches!(day_phase(world.turn()), DayPhase::Dusk | DayPhase::Night);
        let mut shine = |center: Vector2, r: f32| {
            let rect = Rect2::new(center - Vector2::splat(r), Vector2::splat(2. * r));
            c.draw_texture_rect(&light, rect, false);
        };
        for y in b..v {
            for x in a..u {
                let p = GridPos::new(level, x, y);
                if matches!(world.camp_tile(p), Some('*' | 'l')) && !world.covered(p) {
                    shine(
                        at(x, y) + Vector2::splat(16.),
                        if dim { 82. } else { 38. } + (beat % 3) as f32,
                    );
                }
            }
        }
        for p in &data().camp.plots {
            if !world.plot_present(p) {
                continue;
            }
            let (x, y) = p.outside();
            if p.site == Site::Inn && !world.roof_closed(p) {
                for (i, j) in [
                    (16., 135.),
                    (142., 123.),
                    (399., 123.),
                    (181., 220.),
                    (399., 245.),
                    (148., 48.),
                    (354., 48.),
                    (213., 300.),
                    (298., 300.),
                ] {
                    shine(
                        at(p.x, p.y) + Vector2::new(i, j),
                        if dim { 80. } else { 41. },
                    );
                }
            } else if dim && x >= a && x <= u && y >= b && y <= v && world.roof_closed(p) {
                shine(at(x, y) - Vector2::new(5., 11.), 58.);
            }
        }
    }

    pub(crate) fn camp_plots(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: (i32, i32, i32, i32),
    ) {
        let (x0, y0, x1, y1) = bounds;
        let level = world.player().pos.level;
        for plot in &data().camp.plots {
            let (w, h) = plot.size();
            if plot.x + w <= x0 || plot.x >= x1 || plot.y + h <= y0 || plot.y >= y1 {
                continue;
            }
            if !world.plot_present(plot) {
                continue;
            }
            let open = !world.roof_closed(plot);
            let (path, frame) = sheet(plot, world, open);
            let origin = at(plot.x, plot.y);
            let size = at(w, h);
            if let Some(texture) = self.sheet(path) {
                c.draw_rect(
                    Rect2::new(origin + Vector2::new(3., 4.), size),
                    Color::from_rgba8(15, 9, 25, 130),
                );
                c.draw_texture_rect_region(
                    &texture,
                    Rect2::new(origin, size),
                    Rect2::new(Vector2::new(size.x * frame as f32, 0.), size),
                );
            }
            if !open {
                continue;
            }
            if plot.site == Site::Inn {
                self.common_room(c, world, origin, beat);
                continue;
            }
            for (dy, row) in plot.plan().rows.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    let pos = GridPos::new(level, plot.x + dx as i32, plot.y + dy as i32);
                    let frame = match ch {
                        '1'..='5' => ch as u32 - '1' as u32,
                        'T' | 'V' | 'H' | 'G' => 5,
                        _ => continue,
                    };
                    self.blit_sheet(c, "camp/fittings", frame, at(pos.x, pos.y), false);
                }
            }
        }
    }

    fn common_room(&self, c: &mut Gd<CanvasItem>, world: &World, origin: Vector2, beat: u32) {
        let phase = day_phase(world.turn());
        let mut seat = |name: &str, x: i32, y: i32, left: bool| {
            let pose = ((beat + x as u32) / 3) % 2;
            self.blit_sheet(
                c,
                &format!("camp/seated_{name}"),
                pose,
                origin + at(x, y),
                left,
            );
        };
        // All the seated figures occupy solid bench tiles. The aisle
        // down the middle stays clear regardless of who is in camp.
        seat("old_digger", 3, 3, false);
        seat("digger", 4, 3, true);
        seat("ranger", 2, 4, false);
        seat("old_digger", 5, 4, true);
        if phase != DayPhase::Night
            && !world.hire().hands.iter().any(|h| {
                h.trade == dungeon_core::Trade::Porter
                    && matches!(h.lot, dungeon_core::Lot::Out | dungeon_core::Lot::Broken)
            })
        {
            seat("porter", 11, 7, false)
        }
        if matches!(
            phase,
            DayPhase::Midday | DayPhase::Afternoon | DayPhase::Dusk
        ) {
            seat("digger", 4, 6, false);
            seat("barbarian", 5, 6, true);
        }
        if phase == DayPhase::Dusk {
            seat("thief", 3, 7, false);
            seat("gravedigger", 6, 7, true);
            seat("warrior", 12, 7, true);
        }
        if let Some(crew) = world.seated_rival() {
            for (name, x, y, flip) in [
                ("rival_looter", 11, 3, false),
                ("man_at_arms", 12, 3, true),
                ("mage", 10, 4, false),
                ("gravedigger", 13, 4, true),
            ]
            .into_iter()
            .take(crew.members as usize)
            {
                seat(name, x, y, flip)
            }
            let chalk = Color::from_rgb(0.96, 0.87, 0.69);
            let p = origin + at(11, 4) + Vector2::new(16., 13.);
            for n in 0..3 {
                let dx = if (crew.home >> n) & 1 == 0 { 3. } else { -3. };
                let start = p + Vector2::new(n as f32 * 5., -4.);
                c.draw_line_ex(start, start + Vector2::new(dx, 9.), chalk)
                    .width(2.)
                    .done();
            }
        }
        if world.memorial_cup() {
            let p = origin + Vector2::new(264., 72.);
            c.draw_rect(
                Rect2::new(p, Vector2::new(9., 9.)),
                Color::from_rgba8(47, 22, 32, 255),
            );
            c.draw_rect(
                Rect2::new(p + Vector2::ONE, Vector2::new(7., 2.)),
                Color::from_rgba8(240, 189, 111, 255),
            );
        }
    }
}
