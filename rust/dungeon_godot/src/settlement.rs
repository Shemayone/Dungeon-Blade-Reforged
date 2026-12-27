//! The camp is drawn on the same square grid as its terrain and people.
use crate::{
    art::{Art, Pose},
    figure,
    paint::TILE,
};
use dungeon_core::{
    camp_walkers::{Activity, CampWalker},
    data::data,
    light::{day_phase, DayPhase},
    settlement::{Plot, Site},
    wanderers::Trace,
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
            let who = world.walker_name(walker.route);
            let look = figure::named(world, &who, Some(walker.background));
            if self.at_work(c, &walker, &look, frame) {
                continue;
            }
            if walker.activity == Activity::Walking {
                self.player(
                    c,
                    at(p.x, p.y),
                    walker.facing_right,
                    frame,
                    Some(&look),
                    Pose::Idle,
                );
            } else {
                let pair = if walker.activity == Activity::Mug {
                    0
                } else {
                    2
                };
                self.customer(
                    c,
                    (&look, walker.background),
                    pair + (frame / 3) % 2,
                    at(p.x, p.y),
                    !walker.facing_right,
                );
            }
        }
        if world.at_camp() {
            for sleeper in world.camp_sleepers() {
                let p = sleeper.pos;
                let frame = beat.wrapping_add(sleeper.route as u32);
                let who = world.walker_name(sleeper.route);
                let look = figure::named(world, &who, Some(sleeper.background));
                self.customer(
                    c,
                    (&look, sleeper.background),
                    4 + (frame / 4) % 2,
                    at(p.x, p.y),
                    false,
                );
            }
        }
    }

    /// Somebody with a mug (from frame 0), with a skin (2) or in bed (4).
    fn customer(
        &self,
        c: &mut Gd<CanvasItem>,
        (look, background): (&str, dungeon_core::Background),
        frame: u32,
        at: Vector2,
        left: bool,
    ) {
        if look.starts_with(figure::MADE) {
            self.blit_sheet(c, &format!("camp/customer_{look}"), frame, at, left);
        } else {
            let row = background as u32 * 6;
            self.blit_sheet(c, "camp/customers", row + frame, at, left);
        }
    }

    /// Somebody out on a burial field with a tool or a torch in hand, or
    /// sitting down. False for those who are only passing.
    fn at_work(&self, c: &mut Gd<CanvasItem>, w: &CampWalker, look: &str, frame: u32) -> bool {
        let (p, left) = (at(w.pos.x, w.pos.y), !w.facing_right);
        // Two beats bent over it, one to lift or to draw back.
        let swing = u32::from((frame / 2) % 3 == 2);
        let does = match w.activity {
            // Nobody walks about under a mound without a torch.
            Activity::Walking if w.pos.level == 1 => Activity::Search,
            does => does,
        };
        let (sheet, first) = if look.starts_with(figure::MADE) {
            (format!("camp/digger_{look}"), 0)
        } else {
            ("camp/diggers".to_string(), w.background as u32 * 4)
        };
        let bare = crate::game::bare(look);
        match does {
            Activity::Probe => {
                let sheets = [bare.as_str(), "held_pole"];
                self.player_dressed(c, p, w.facing_right, frame, &sheets, Pose::Idle)
            }
            Activity::Dig | Activity::Unearth => self.blit_sheet(c, &sheet, first + swing, p, left),
            Activity::Break => self.blit_sheet(c, &sheet, first + 3 - swing, p, left),
            Activity::Carry => {
                // Both hands are on the sack.
                self.player_dressed(c, p, w.facing_right, frame, &[&bare], Pose::Idle);
                self.blit_sheet(c, "camp/life", 0, p, left)
            }
            Activity::Ready | Activity::Search | Activity::Wary => {
                let sheets = [bare.as_str(), "held_torch"];
                self.player_dressed(c, p, w.facing_right, frame, &sheets, Pose::Idle)
            }
            Activity::Sort | Activity::Camp => {
                self.blit_sheet(c, &format!("camp/seated_{look}"), (frame / 3) % 2, p, left)
            }
            _ => false,
        }
    }

    /// A pit, a spoil heap or a fire of those people.
    pub(crate) fn trace(&self, c: &mut Gd<CanvasItem>, what: Trace, beat: u32, at: Vector2) {
        let (sheet, frame) = match what {
            Trace::Pit(depth) => ("surface/pits", u32::from(depth)),
            Trace::Old => ("surface/pits", 4),
            Trace::Heap(size) => ("surface/pits", 5 + u32::from(size)),
            Trace::Fire => ("surface/features", 12 + beat % 2),
        };
        self.blit_sheet(c, sheet, frame, at, false);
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
                    (22., 140.),
                    (100., 8.),
                    (248., 8.),
                    (142., 130.),
                    (321., 130.),
                    (370., 130.),
                    (15., 184.),
                    (149., 203.),
                    (234., 203.),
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
        self.camp_tables(c, world, beat, bounds);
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
        // All the seated figures occupy solid bench tiles. The aisle
        // down the middle stays clear regardless of who is in camp.
        let mut seat = |name: &str, x: i32, y: i32, left: bool| {
            self.sitter(c, name, origin + at(x, y), beat + x as u32, left);
        };
        seat("old_digger", 3, 3, false);
        seat("ranger", 2, 4, false);
        seat("old_digger", 5, 4, true);
        if phase != DayPhase::Night
            && !world.hire().hands.iter().any(|h| {
                h.trade == dungeon_core::Trade::Porter
                    && matches!(h.lot, dungeon_core::Lot::Out | dungeon_core::Lot::Broken)
            })
        {
            seat("porter", 8, 3, false)
        }
        if matches!(phase, DayPhase::Dusk | DayPhase::Night) {
            seat("digger", 4, 3, true);
            seat("warrior", 10, 4, true);
        }
        if phase == DayPhase::Dusk {
            seat("thief", 7, 4, false);
            seat("gravedigger", 9, 3, true);
        }
        if world.memorial_cup() {
            let p = origin + Vector2::new(168., 34.);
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

    /// Somebody on a bench.
    fn sitter(&self, c: &mut Gd<CanvasItem>, name: &str, at: Vector2, beat: u32, left: bool) {
        let look = figure::person(name, at.x.to_bits() as u64);
        self.blit_sheet(c, &format!("camp/seated_{look}"), (beat / 3) % 2, at, left);
    }

    /// The tables before the alehouse, and who has a mug in front of them at
    /// this hour. A table is three tiles long; its ends are for sitting.
    pub(crate) fn camp_tables(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: (i32, i32, i32, i32),
    ) {
        let (x0, y0, x1, y1) = bounds;
        let level = world.player().pos.level;
        let Some(sheet) = self.sheet("camp/tables") else {
            return;
        };
        let letter = |x: i32, y: i32| {
            let p = GridPos::new(level, x, y);
            world
                .camp_tile(p)
                .filter(|ch| "!%~".contains(*ch) && world.camp_plot(p).is_none())
        };
        let phase = day_phase(world.turn());
        let out = matches!(
            phase,
            DayPhase::Midday | DayPhase::Afternoon | DayPhase::Dusk
        );
        let crew = world.seated_rival();
        for y in y0..y1 {
            for x in x0 - 2..x1 {
                let Some(ch) = letter(x, y).filter(|ch| letter(x - 1, y) != Some(*ch)) else {
                    continue;
                };
                let n = ((x + y / 2) % 4) as f32;
                c.draw_texture_rect_region(
                    &sheet,
                    Rect2::new(at(x, y), at(3, 1)),
                    Rect2::new(Vector2::new(n * 192., 0.), Vector2::new(192., 64.)),
                );
                let upper = y % 4 == 0;
                let pair: [Option<&str>; 2] = match ch {
                    '~' => {
                        let all = ["rival_looter", "man_at_arms", "mage", "gravedigger"];
                        let there = crew.map_or(0, |c| c.members as usize).min(4);
                        let at = if upper { 0 } else { 2 };
                        [at, at + 1].map(|n| (n < there).then(|| all[n]))
                    }
                    '!' if out => [Some("digger"), Some("barbarian")],
                    '%' if phase == DayPhase::Dusk => [Some("wanderer"), None],
                    _ => [None, None],
                };
                for (n, who) in pair.into_iter().enumerate() {
                    if let Some(who) = who {
                        let seat = at(x + 2 * n as i32, y);
                        self.sitter(c, who, seat, beat + (x + y) as u32 + 5 * n as u32, n == 1);
                    }
                }
                // The tally of what the crew has brought home, in chalk.
                if let Some(crew) = crew.filter(|_| ch == '~' && !upper) {
                    let chalk = Color::from_rgb(0.96, 0.87, 0.69);
                    let p = at(x + 1, y) + Vector2::new(10., 13.);
                    for n in 0..3 {
                        let dx = if (crew.home >> n) & 1 == 0 { 3. } else { -3. };
                        let start = p + Vector2::new(n as f32 * 5., -4.);
                        c.draw_line_ex(start, start + Vector2::new(dx, 7.), chalk)
                            .width(2.)
                            .done();
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::art::background_slug;
    use dungeon_core::Background;

    /// How many frames of 64 pixels a sheet holds, from its PNG header.
    fn frames(sheet: &str) -> u32 {
        let art = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/art/");
        let png = std::fs::read(format!("{art}{sheet}.png")).expect("the sheet is there");
        u32::from_be_bytes(png[16..20].try_into().unwrap()) / 64
    }

    #[test]
    fn everybody_at_work_on_the_moor_has_a_picture() {
        assert!(frames("camp/diggers") >= 4 * Background::ALL.len() as u32);
        assert_eq!(frames("surface/pits"), 8);
        for b in Background::ALL {
            let look = background_slug(b);
            assert!(frames(&format!("player/{look}_bare_d")) > 0);
            assert_eq!(frames(&format!("camp/seated_{look}")), 2, "{look}");
        }
    }
}
