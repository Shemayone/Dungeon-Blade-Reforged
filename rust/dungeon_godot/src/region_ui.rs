//! The map at the camp's signpost: the camp in the middle, the three
//! rings of the barrow country round it, and every burial ground the
//! looter knows the way to. One of them is chosen and walked to.

use godot::classes::{CanvasItem, Control, IControl, InputEvent, InputEventMouseButton};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::front::{FAINT, GOLD, INK, LINE, PANEL, RAISED};
use crate::game::Game;

const MOOR: Color = Color::from_rgba8(24, 38, 33, 255);
const TURF: Color = Color::from_rgba8(74, 104, 72, 255);
const TURF_DARK: Color = Color::from_rgba8(44, 66, 50, 255);
const STONE: Color = Color::from_rgba8(150, 150, 140, 255);
const DARK: Color = Color::from_rgba8(8, 8, 10, 255);
const FIRE: Color = Color::from_rgba8(240, 150, 60, 255);
const TOP: f32 = 54.0;
const BOTTOM: f32 = 96.0;

/// What kind of ground a field is, for its drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ground {
    Cairns,
    Barrows,
    Maze,
    Deep,
}

/// A field as the map shows it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Spot {
    pub slot: usize,
    pub name: String,
    pub ground: Ground,
    pub ring: usize,
    /// Which of its ring's fields it is, and of how many.
    pub nth: usize,
    pub of: usize,
    pub known: bool,
    pub visited: bool,
    /// The field the camp's trail leads to now.
    pub here: bool,
    /// The walk, in words.
    pub walk: String,
    pub note: String,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RegionData {
    /// Turns the picture a little, so that no two regions lie alike.
    pub seed: u64,
    pub rings: Vec<String>,
    pub spots: Vec<Spot>,
    /// Why nobody can set out now, if they cannot.
    pub held: String,
    /// The world after the ending, by its key, and the ending's title.
    pub after: Option<&'static str>,
    pub after_title: String,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct RegionUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    data: RegionData,
    /// The chosen field, as a place in `data.spots`.
    chosen: usize,
    glow: f64,
}

#[godot_api]
impl IControl for RegionUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            data: RegionData::default(),
            chosen: 0,
            glow: 0.0,
        }
    }

    fn process(&mut self, delta: f64) {
        if self.base().is_visible() {
            self.glow += delta;
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let size = self.base().get_size();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, px: i32, col: Color| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at + Vector2::new(1.0, 1.0), s)
                    .font_size(px + 4)
                    .modulate(Color::from_rgba(0.0, 0.0, 0.0, 0.85))
                    .done();
                c.draw_string_ex(font, at, s)
                    .font_size(px + 4)
                    .modulate(col)
                    .done();
            }
        };
        let width = |s: &str, px: i32| {
            font.as_ref()
                .map_or(0.0, |f| f.get_string_size_ex(s).font_size(px + 4).done().x)
        };
        c.draw_rect(Rect2::new(Vector2::ZERO, size), PANEL);
        let ground = Rect2::new(
            Vector2::new(16.0, TOP),
            Vector2::new(size.x - 32.0, size.y - TOP - BOTTOM),
        );
        c.draw_rect(ground, MOOR);
        c.draw_rect_ex(ground, LINE).filled(false).width(2.0).done();

        let (middle, reach) = self.layout(size);
        // The rings, farthest first, each a little lighter than the moor.
        let rings = self.data.rings.len().max(1);
        for r in (0..rings).rev() {
            let radius = reach * edge_of(r, rings);
            let points = oval(middle, radius, 72);
            c.draw_colored_polygon(&points, ring_colour(self.data.after, rings - r));
            let mut edge = points.clone();
            edge.push(points.get(0).unwrap_or(middle));
            c.draw_polyline_ex(&edge, LINE).width(1.0).done();
            if let Some(name) = self.data.rings.get(r) {
                // The name sits just inside the ring's edge, wherever
                // no field stands near it.
                let label = capital(name);
                let half = Vector2::new(width(&label, 12) / 2.0, -5.0);
                let taken: Vec<Vector2> = self
                    .data
                    .spots
                    .iter()
                    .filter(|s| s.known)
                    .flat_map(|s| {
                        let at = self.place(s, middle, reach);
                        [at, at + Vector2::new(0.0, 36.0)]
                    })
                    .collect();
                let best = [-90.0f32, 90.0, -50.0, -130.0, 50.0, 130.0, 0.0, 180.0]
                    .into_iter()
                    .map(|deg| {
                        let a = deg.to_radians();
                        let pull = if deg == 0.0 || deg == 180.0 {
                            0.86
                        } else {
                            0.92
                        };
                        middle + Vector2::new(a.cos() * radius.x, a.sin() * radius.y) * pull
                    })
                    .map(|at| {
                        let clear = taken
                            .iter()
                            .map(|t| {
                                let d = *t - at;
                                // Words are wide: nearness sideways counts less.
                                Vector2::new(d.x * 0.5, d.y).length()
                            })
                            .fold(f32::MAX, f32::min);
                        (at, clear)
                    })
                    .fold((middle, -1.0), |best, next| {
                        // The first place with room enough wins.
                        if best.1 >= 44.0 || next.1 <= best.1 {
                            best
                        } else {
                            next
                        }
                    })
                    .0;
                text(&mut c, best - half, &label, 12, FAINT);
            }
        }

        // The trails, under everything that stands on them.
        for spot in self.data.spots.iter().filter(|s| s.known) {
            let at = self.place(spot, middle, reach);
            let col = if spot.here { GOLD } else { FAINT };
            trail(&mut c, middle, at, col, spot.visited);
        }
        // After the ending the sky over the country says which.
        match self.data.after {
            Some("quiet_moor") => {
                let sun = Vector2::new(ground.position.x + 70.0, ground.position.y + 60.0);
                c.draw_circle(sun, 30.0, Color::from_rgba(1.0, 0.85, 0.47, 0.25));
                c.draw_circle(sun, 18.0, Color::from_rgba(1.0, 0.94, 0.68, 0.8));
            }
            Some("two_queens") => {
                let moon = Vector2::new(ground.end().x - 80.0, ground.position.y + 64.0);
                c.draw_circle(moon, 32.0, Color::from_rgba(0.47, 0.13, 0.2, 0.5));
                c.draw_circle(moon, 22.0, Color::from_rgba(0.7, 0.2, 0.19, 0.9));
            }
            Some("new_serpent") => {
                // One red eye open over the deep field.
                if let Some(deep) = self.data.spots.iter().find(|s| s.ground == Ground::Deep) {
                    let eye = self.place(deep, middle, reach) - Vector2::new(0.0, 44.0);
                    let beat = 0.8 + 0.2 * (self.glow * 2.0).sin() as f32;
                    c.draw_colored_polygon(
                        &oval(eye, Vector2::new(26.0, 9.0) * beat, 24),
                        Color::from_rgba(0.87, 0.34, 0.19, 0.9),
                    );
                    c.draw_circle(eye, 4.5 * beat, Color::from_rgba(1.0, 0.95, 0.69, 1.0));
                }
            }
            _ => {}
        }
        let town = self.data.after == Some("last_of_the_line");
        if town {
            town_walls(&mut c, middle);
        }
        camp(&mut c, middle, self.glow);
        let camp_name = if town { "The town" } else { "The camp" };
        text(
            &mut c,
            middle + Vector2::new(-width(camp_name, 13) / 2.0, 34.0),
            camp_name,
            13,
            INK,
        );

        for (i, spot) in self.data.spots.iter().enumerate() {
            if !spot.known {
                continue;
            }
            let at = self.place(spot, middle, reach);
            if i == self.chosen {
                let beat = 1.0 + 0.08 * (self.glow * 3.0).sin() as f32;
                let ring = oval(at, Vector2::new(34.0, 24.0) * beat, 40);
                let mut edge = ring.clone();
                edge.push(ring.get(0).unwrap_or(at));
                c.draw_polyline_ex(&edge, GOLD).width(2.0).done();
            }
            field(&mut c, at, spot.ground, spot.visited);
            let col = if i == self.chosen { GOLD } else { INK };
            text(
                &mut c,
                at + Vector2::new(-width(&spot.name, 13) / 2.0, 40.0),
                &spot.name,
                13,
                col,
            );
        }

        text(
            &mut c,
            Vector2::new(26.0, 34.0),
            "The barrow country",
            20,
            GOLD,
        );
        if !self.data.after_title.is_empty() {
            let after = format!("after {}", self.data.after_title.to_lowercase());
            text(&mut c, Vector2::new(240.0, 34.0), &after, 14, FAINT);
        }
        let known = self.data.spots.iter().filter(|s| s.known).count();
        let tally = format!("{known} of {} burial grounds known", self.data.spots.len());
        text(
            &mut c,
            Vector2::new(size.x - 26.0 - width(&tally, 14), 34.0),
            &tally,
            14,
            FAINT,
        );

        let foot = Rect2::new(
            Vector2::new(16.0, size.y - BOTTOM + 6.0),
            Vector2::new(size.x - 32.0, BOTTOM - 34.0),
        );
        c.draw_rect(foot, RAISED);
        if let Some(spot) = self.data.spots.get(self.chosen) {
            let head = format!("{}   {}", spot.name, spot.walk);
            text(
                &mut c,
                foot.position + Vector2::new(12.0, 24.0),
                &head,
                16,
                GOLD,
            );
            let below = if self.data.held.is_empty() {
                spot.note.clone()
            } else {
                format!("{}  {}", spot.note, self.data.held)
            };
            text(
                &mut c,
                foot.position + Vector2::new(12.0, 48.0),
                &below,
                14,
                INK,
            );
        }
        text(
            &mut c,
            Vector2::new(26.0, size.y - 10.0),
            "Arrows or Tab: choose a burial ground   Enter: walk there   Esc: close",
            14,
            FAINT,
        );
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        let Ok(button) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        if !button.is_pressed() || button.get_button_index() != MouseButton::LEFT {
            return;
        }
        let size = self.base().get_size();
        let (middle, reach) = self.layout(size);
        let at = button.get_position();
        let hit = self
            .data
            .spots
            .iter()
            .position(|s| s.known && (self.place(s, middle, reach) - at).length() < 36.0);
        if let Some(hit) = hit {
            let again = hit == self.chosen;
            self.chosen = hit;
            self.base_mut().queue_redraw();
            if again || button.is_double_click() {
                if let Some(mut game) = self.game.clone() {
                    game.call_deferred("region_walk", &[]);
                }
            }
        }
    }
}

impl RegionUi {
    /// The middle of the picture and how far the last ring reaches.
    fn layout(&self, size: Vector2) -> (Vector2, Vector2) {
        let middle = Vector2::new(size.x / 2.0, TOP + (size.y - TOP - BOTTOM) / 2.0);
        let reach = Vector2::new(size.x / 2.0 - 110.0, (size.y - TOP - BOTTOM) / 2.0 - 46.0);
        (middle, reach)
    }

    /// Where a field stands: on its ring, the ring's fields spread
    /// round it, the whole turned by the region's seed.
    fn place(&self, spot: &Spot, middle: Vector2, reach: Vector2) -> Vector2 {
        let rings = self.data.rings.len().max(1);
        let turn = (self.data.seed % 360) as f32 / 360.0;
        let skew = ((self.data.seed >> 9).wrapping_add(spot.slot as u64 * 37) % 100) as f32 / 100.0;
        let angle = std::f32::consts::TAU
            * (turn
                + spot.ring as f32 * 0.13
                + (spot.nth as f32 + 0.3 * (skew - 0.5)) / spot.of.max(1) as f32);
        let inner = if spot.ring == 0 {
            0.12
        } else {
            edge_of(spot.ring - 1, rings)
        };
        let out = inner + (edge_of(spot.ring, rings) - inner) * 0.6;
        middle + Vector2::new(angle.cos() * reach.x, angle.sin() * reach.y) * out
    }

    pub(crate) fn show(&mut self, data: RegionData) {
        self.chosen = data.spots.iter().position(|s| s.here).unwrap_or(0);
        self.data = data;
        self.base_mut().queue_redraw();
    }

    /// The next known field round the map, or the one before.
    pub(crate) fn cycle(&mut self, by: i32) {
        let known: Vec<usize> = (0..self.data.spots.len())
            .filter(|i| self.data.spots[*i].known)
            .collect();
        if known.is_empty() {
            return;
        }
        let at = known.iter().position(|i| *i == self.chosen).unwrap_or(0) as i32;
        let next = (at + by).rem_euclid(known.len() as i32) as usize;
        self.chosen = known[next];
        self.base_mut().queue_redraw();
    }

    /// The slot of the chosen field, and whether it is the one in hand.
    pub(crate) fn chosen(&self) -> Option<(usize, bool)> {
        self.data.spots.get(self.chosen).map(|s| (s.slot, s.here))
    }

    /// What the map shows: for the test scripts.
    pub(crate) fn line(&self) -> String {
        let known = self.data.spots.iter().filter(|s| s.known).count();
        let chosen = self
            .data
            .spots
            .get(self.chosen)
            .map_or(String::new(), |s| format!("{} note {}", s.name, s.note));
        format!("known {known} of {} chosen {chosen}", self.data.spots.len())
    }
}

/// How far out a ring's edge lies, of the whole reach: the near ring
/// is given more than its share, for its fields crowd the camp.
fn edge_of(ring: usize, rings: usize) -> f32 {
    let share = (ring + 1) as f32 / rings.max(1) as f32;
    0.25 + 0.75 * share.powf(1.15)
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn oval(middle: Vector2, radius: Vector2, steps: usize) -> PackedVector2Array {
    (0..steps)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / steps as f32;
            middle + Vector2::new(a.cos() * radius.x, a.sin() * radius.y)
        })
        .collect()
}

/// A trodden line from the camp: whole where the looter has walked it,
/// broken where they have only been told of it.
fn trail(c: &mut Gd<CanvasItem>, from: Vector2, to: Vector2, col: Color, walked: bool) {
    // Clear of the camp's stakes at one end and the mounds at the other.
    let whole = (to - from).length().max(1.0);
    let dir = (to - from) / whole;
    let side = Vector2::new(-dir.y, dir.x);
    let from = from + dir * 26.0;
    let length = (whole - 26.0 - 30.0).max(0.0);
    let steps = (length / 9.0) as i32;
    // The trail wanders a little, as trails do, and comes straight in.
    let sway = |i: f32| {
        let along = i * 9.0 / length.max(1.0);
        (i * 0.55).sin() * 5.0 * (along * (1.0 - along) * 4.0).min(1.0)
    };
    for i in 0..steps {
        if !walked && i % 3 == 2 {
            continue;
        }
        let a = from + dir * (i as f32 * 9.0) + side * sway(i as f32);
        let b = from + dir * (i as f32 * 9.0 + 5.0) + side * sway(i as f32 + 0.55);
        c.draw_line_ex(a, b, Color::from_rgba(col.r, col.g, col.b, 0.75))
            .width(2.0)
            .done();
    }
}

/// The rings' colour, nearest lightest, as the world after the ending
/// has it.
fn ring_colour(after: Option<&str>, out: usize) -> Color {
    let light = 0.03 * out as f32;
    match after {
        Some("quiet_moor") => Color::from_rgba(0.17 + light, 0.22, 0.14, 0.5),
        Some("two_queens") => Color::from_rgba(0.2 + light, 0.12, 0.14, 0.5),
        Some("new_serpent") => Color::from_rgba(0.08 + light * 0.7, 0.1, 0.16, 0.55),
        _ => Color::from_rgba(0.12 + light, 0.2, 0.17, 0.5),
    }
}

/// The town the camp became: a stone wall round it and roofs within.
fn town_walls(c: &mut Gd<CanvasItem>, at: Vector2) {
    let wall = oval(at, Vector2::new(46.0, 30.0), 48);
    let mut edge = wall.clone();
    edge.push(wall.get(0).unwrap_or(at));
    c.draw_polyline_ex(&edge, Color::from_rgba8(150, 140, 120, 255))
        .width(4.0)
        .done();
    for (dx, dy) in [(-30.0, -8.0), (28.0, -10.0), (-22.0, 14.0), (24.0, 12.0)] {
        let p = at + Vector2::new(dx, dy);
        let roof = PackedVector2Array::from(&[
            p + Vector2::new(-6.0, 3.0),
            p + Vector2::new(0.0, -5.0),
            p + Vector2::new(6.0, 3.0),
        ]);
        c.draw_colored_polygon(&roof, Color::from_rgba8(122, 72, 52, 255));
        c.draw_rect(
            Rect2::new(p + Vector2::new(-1.0, 0.0), Vector2::new(2.0, 2.0)),
            FIRE,
        );
    }
}

/// The camp: a ring of stakes, two roofs and a fire.
fn camp(c: &mut Gd<CanvasItem>, at: Vector2, glow: f64) {
    for i in 0..14 {
        let a = std::f32::consts::TAU * i as f32 / 14.0;
        let p = at + Vector2::new(a.cos() * 20.0, a.sin() * 13.0);
        c.draw_rect(
            Rect2::new(p - Vector2::new(1.5, 5.0), Vector2::new(3.0, 7.0)),
            Color::from_rgba8(120, 92, 60, 255),
        );
    }
    for dx in [-9.0, 7.0] {
        let roof = PackedVector2Array::from(&[
            at + Vector2::new(dx - 6.0, 2.0),
            at + Vector2::new(dx, -8.0),
            at + Vector2::new(dx + 6.0, 2.0),
        ]);
        c.draw_colored_polygon(&roof, Color::from_rgba8(150, 120, 84, 255));
    }
    let flick = 2.0 + 0.6 * (glow * 7.0).sin() as f32;
    c.draw_circle(
        at + Vector2::new(0.0, 5.0),
        flick + 1.5,
        Color::from_rgba(0.95, 0.5, 0.15, 0.35),
    );
    c.draw_circle(at + Vector2::new(0.0, 5.0), flick, FIRE);
}

/// A mound seen from the side: turf over a dark line of ground.
fn mound(c: &mut Gd<CanvasItem>, at: Vector2, w: f32, h: f32, col: Color) {
    let mut points = PackedVector2Array::new();
    for i in 0..=16 {
        let a = std::f32::consts::PI * i as f32 / 16.0;
        points.push(at + Vector2::new(-a.cos() * w, -a.sin() * h));
    }
    c.draw_colored_polygon(&points, col);
    c.draw_polyline_ex(&points, Color::from_rgba(0.0, 0.0, 0.0, 0.6))
        .width(1.0)
        .done();
}

fn stones(c: &mut Gd<CanvasItem>, at: Vector2, col: Color) {
    for (dx, dy, r) in [(-4.0, 0.0, 3.5), (3.0, 0.5, 3.0), (-0.5, -4.0, 3.0)] {
        c.draw_circle(at + Vector2::new(dx, dy), r, col);
        c.draw_circle(
            at + Vector2::new(dx - 0.8, dy - 0.8),
            r * 0.45,
            Color::from_rgba(1.0, 1.0, 1.0, 0.18),
        );
    }
}

/// A burial ground, by what stands on it. Ground nobody the looter
/// knows has walked is drawn dimmer.
fn field(c: &mut Gd<CanvasItem>, at: Vector2, ground: Ground, visited: bool) {
    let dim = if visited { 1.0 } else { 0.62 };
    let shade = |col: Color| Color::from_rgba(col.r * dim, col.g * dim, col.b * dim, 1.0);
    c.draw_colored_polygon(
        &oval(at + Vector2::new(0.0, 6.0), Vector2::new(28.0, 9.0), 24),
        Color::from_rgba(0.0, 0.0, 0.0, 0.35),
    );
    match ground {
        Ground::Cairns => {
            for (dx, dy) in [(-15.0, 4.0), (0.0, -3.0), (14.0, 5.0)] {
                stones(c, at + Vector2::new(dx, dy), shade(STONE));
            }
        }
        Ground::Barrows => {
            mound(
                c,
                at + Vector2::new(-12.0, 4.0),
                11.0,
                9.0,
                shade(TURF_DARK),
            );
            mound(c, at + Vector2::new(11.0, 5.0), 10.0, 8.0, shade(TURF_DARK));
            mound(c, at + Vector2::new(0.0, 8.0), 15.0, 14.0, shade(TURF));
        }
        Ground::Maze | Ground::Deep => {
            mound(c, at + Vector2::new(-15.0, 5.0), 9.0, 7.0, shade(TURF_DARK));
            mound(c, at + Vector2::new(14.0, 5.0), 9.0, 7.0, shade(TURF_DARK));
            mound(c, at + Vector2::new(0.0, 8.0), 17.0, 17.0, shade(TURF));
            // The way down: a doorway of three stones.
            c.draw_rect(
                Rect2::new(at + Vector2::new(-4.0, -3.0), Vector2::new(8.0, 11.0)),
                DARK,
            );
            for r in [
                Rect2::new(at + Vector2::new(-6.5, -3.0), Vector2::new(2.5, 11.0)),
                Rect2::new(at + Vector2::new(4.0, -3.0), Vector2::new(2.5, 11.0)),
                Rect2::new(at + Vector2::new(-7.0, -5.5), Vector2::new(14.0, 2.5)),
            ] {
                c.draw_rect(r, shade(STONE));
            }
            if ground == Ground::Deep {
                // And under it, more.
                for (i, w) in [12.0, 8.0, 4.0].into_iter().enumerate() {
                    c.draw_rect(
                        Rect2::new(
                            at + Vector2::new(-w / 2.0, 11.0 + i as f32 * 3.5),
                            Vector2::new(w, 2.0),
                        ),
                        shade(Color::from_rgba8(150, 60, 50, 255)),
                    );
                }
            }
        }
    }
}
