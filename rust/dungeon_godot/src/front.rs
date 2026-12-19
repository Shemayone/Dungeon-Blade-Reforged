//! Shared drawing and typography for the opening screens. The parent
//! Control scales the entire page, including hit tests and the name edit.
use godot::classes::{CanvasItem, Control, Font, Texture2D};
use godot::global::HorizontalAlignment;
use godot::prelude::*;

pub const SIZE: Vector2 = Vector2::new(1280.0, 720.0);
pub const PAGE: Rect2 = Rect2::new(Vector2::ZERO, SIZE);
pub const GOLD: Color = Color::from_rgba8(247, 195, 106, 255);
pub const LIGHT: Color = Color::from_rgba8(255, 234, 185, 255);
pub const INK: Color = Color::from_rgba8(241, 226, 205, 255);
pub const FAINT: Color = Color::from_rgba8(193, 169, 147, 255);
pub const LINE: Color = Color::from_rgba8(132, 91, 56, 255);
pub const PANEL: Color = Color::from_rgba8(22, 16, 16, 234);
pub const RAISED: Color = Color::from_rgba8(65, 40, 30, 240);
pub const RED: Color = Color::from_rgba8(125, 34, 24, 245);

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect2 {
    Rect2::new(Vector2::new(x, y), Vector2::new(w, h))
}

pub struct Page {
    pub c: Gd<CanvasItem>,
    pub body: Gd<Font>,
    title: Gd<Font>,
    stroke: f32,
}

impl Page {
    pub fn new(control: Gd<Control>, background: &Gd<Texture2D>, title: Gd<Font>) -> Self {
        let body = control.get_theme_default_font().unwrap();
        let scale = control.get_global_transform().scale();
        let view = control.get_viewport_rect().size / scale;
        // A border thinner than a physical pixel can disappear entirely.
        let stroke = (1. / scale.x).max(1.);
        let mut c = control.upcast::<CanvasItem>();
        let bars = ((SIZE - view) * 0.5).floor();
        c.draw_rect(Rect2::new(bars, view + Vector2::ONE), Color::BLACK);
        c.draw_texture_rect(background, PAGE, false);
        Self {
            c,
            body,
            title,
            stroke,
        }
    }

    pub fn text(&self, x: f32, y: f32, s: &str, size: i32, color: Color) {
        self.c
            .draw_string_ex(&self.body, Vector2::new(x, y), s)
            .font_size(size)
            .modulate(color)
            .done();
    }

    pub fn heading(&self, x: f32, y: f32, s: &str, size: i32) {
        self.c
            .draw_string_ex(&self.title, Vector2::new(x, y), s)
            .font_size(size)
            .modulate(GOLD)
            .done();
    }

    pub fn center(&self, area: Rect2, s: &str, size: i32, color: Color) {
        let baseline = (self.title.get_ascent_ex().font_size(size).done()
            - self.title.get_descent_ex().font_size(size).done())
            * 0.5;
        let at = Vector2::new(area.position.x, area.center().y + baseline).round();
        self.c
            .draw_string_ex(&self.title, at + Vector2::DOWN * 2.0, s)
            .alignment(HorizontalAlignment::CENTER)
            .width(area.size.x)
            .font_size(size)
            .modulate(Color::from_rgba(0., 0., 0., color.a * 0.8))
            .done();
        self.c
            .draw_string_ex(&self.title, at, s)
            .alignment(HorizontalAlignment::CENTER)
            .width(area.size.x)
            .font_size(size)
            .modulate(color)
            .done();
    }

    pub fn paragraph(&self, area: Rect2, s: &str, size: i32, color: Color) {
        self.c
            .draw_multiline_string_ex(&self.body, area.position, s)
            .width(area.size.x)
            .max_lines(
                (area.size.y / self.body.get_height_ex().font_size(size).done()).ceil() as i32,
            )
            .font_size(size)
            .modulate(color)
            .done();
    }

    pub fn outline(&mut self, area: Rect2, color: Color) {
        self.c
            .draw_rect_ex(area, color)
            .filled(false)
            .width(self.stroke)
            .done();
    }

    pub fn jewel(&mut self, center: Vector2, radius: f32, color: Color) {
        let points = [Vector2::UP, Vector2::RIGHT, Vector2::DOWN, Vector2::LEFT]
            .map(|dir| center + dir * radius);
        self.c
            .draw_colored_polygon(&PackedVector2Array::from(&points[..]), color);
    }

    pub fn rule(&mut self, x: f32, y: f32, width: f32) {
        self.c.draw_rect(rect(x, y, width, self.stroke), LINE);
        let at = Vector2::new(x + width * 0.5, y);
        self.jewel(at, 6., GOLD);
        self.jewel(at, 4., RED);
    }

    pub fn button(&mut self, area: Rect2, label: &str, size: i32, hot: bool) {
        self.c.draw_rect(area, if hot { RED } else { PANEL });
        self.outline(area, if hot { GOLD } else { LINE });
        self.center(area, label, size, if hot { LIGHT } else { INK });
    }
}
