//! Shared drawing and typography for the opening screens. The parent
//! Control scales the entire page, including hit tests and the name edit.
use godot::classes::{CanvasItem, Control, Font, StyleBox};
use godot::global::HorizontalAlignment;
use godot::prelude::*;

pub const SIZE: Vector2 = Vector2::new(1280.0, 720.0);
pub const PAGE: Rect2 = Rect2::new(Vector2::ZERO, SIZE);
pub const GOLD: Color = Color::from_rgba8(250, 195, 110, 255);
pub const LIGHT: Color = Color::from_rgba8(255, 236, 185, 255);
pub const INK: Color = Color::from_rgba8(251, 236, 205, 255);
pub const FAINT: Color = Color::from_rgba8(175, 192, 181, 255);
pub const LINE: Color = Color::from_rgba8(85, 117, 113, 255);
pub const PANEL: Color = Color::from_rgba8(10, 10, 10, 255);
pub const RAISED: Color = Color::from_rgba8(27, 49, 48, 255);
pub const SELECTED: Color = Color::from_rgba8(112, 37, 24, 255);

/// Use the same nine-patch for custom draws and Godot panels and menus.
pub fn dialog(control: &Control) -> Gd<StyleBox> {
    control
        .get_theme_stylebox_ex("panel")
        .theme_type("PanelContainer")
        .done()
        .unwrap()
}

/// The first letter as a capital: labels come from the middle of
/// sentences ("the old diggers", "iron knife") and head lines of their own.
pub fn capitalised(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect2 {
    Rect2::new(Vector2::new(x, y), Vector2::new(w, h))
}

pub struct Page {
    pub c: Gd<CanvasItem>,
    pub body: Gd<Font>,
    title: Gd<Font>,
    frame: Gd<StyleBox>,
    stroke: f32,
}

impl Page {
    /// Claret behind the speaker, also used on the background picker.
    pub fn portrait_ground(&mut self, frame: Rect2, radius: f32) {
        self.c.draw_rect(frame, Color::from_rgba8(63, 18, 38, 255));
        self.c
            .draw_circle(frame.center(), radius, Color::from_rgba8(128, 40, 59, 255));
    }

    pub fn new(control: Gd<Control>) -> Self {
        let view = control.get_viewport_rect().size / control.get_global_transform().scale();
        let mut page = Self::overlay(control);
        let bars = ((SIZE - view) * 0.5).floor();
        page.c
            .draw_rect(Rect2::new(bars, view + Vector2::ONE), Color::BLACK);
        page
    }

    /// The same type and ornament on windows over the living map.
    pub fn overlay(control: Gd<Control>) -> Self {
        let body = control.get_theme_default_font().unwrap();
        let title = control
            .get_theme_font_ex("title")
            .theme_type("Control")
            .done()
            .unwrap();
        let frame = dialog(&control);
        let scale = control.get_global_transform().scale();
        // Two pixels at the design size, at least one pixel on screen.
        let stroke = (1. / scale.x).max(2.);
        let c = control.upcast::<CanvasItem>();
        Self {
            c,
            body,
            title,
            stroke,
            frame,
        }
    }

    pub fn window(&mut self, area: Rect2) {
        self.c.draw_style_box(&self.frame, area);
    }

    pub fn text(&self, x: f32, y: f32, s: &str, size: i32, color: Color) {
        self.c
            .draw_string_ex(&self.body, Vector2::new(x, y), s)
            .font_size(size + 4)
            .modulate(color)
            .done();
    }

    pub fn heading(&self, x: f32, y: f32, s: &str, size: i32) {
        let size = (size + 2).max(21);
        self.c
            .draw_string_ex(&self.title, Vector2::new(x, y), s)
            .font_size(size)
            .modulate(GOLD)
            .done();
    }

    /// Keep a full generated name or a long title inside its frame.
    pub fn fit_center(&self, area: Rect2, s: &str, mut size: i32, color: Color) {
        while size > 8 {
            let (font, px) = if size >= 20 {
                (&self.title, size + 5)
            } else {
                (&self.body, size + 5)
            };
            if font.get_string_size_ex(s).font_size(px).done().x <= area.size.x {
                break;
            }
            size -= 1;
        }
        self.center(area, s, size, color);
    }

    /// One line from the left of an area, smaller if it has to be.
    pub fn fit_left(&self, area: Rect2, s: &str, mut size: i32, color: Color) {
        while size > 8 && self.body.get_string_size_ex(s).font_size(size + 4).done().x > area.size.x
        {
            size -= 1;
        }
        self.text(
            area.position.x,
            area.position.y + size as f32,
            s,
            size,
            color,
        );
    }

    pub fn center(&self, area: Rect2, s: &str, size: i32, color: Color) {
        let (font, size) = if size >= 20 {
            (&self.title, size + 5)
        } else {
            (&self.body, size + 5)
        };
        let baseline = (font.get_ascent_ex().font_size(size).done()
            - font.get_descent_ex().font_size(size).done())
            * 0.5;
        let at = Vector2::new(area.position.x, area.center().y + baseline).round();
        self.c
            .draw_string_ex(font, at + Vector2::DOWN * 2.0, s)
            .alignment(HorizontalAlignment::CENTER)
            .width(area.size.x)
            .font_size(size)
            .modulate(Color::from_rgba(0., 0., 0., color.a * 0.8))
            .done();
        self.c
            .draw_string_ex(font, at, s)
            .alignment(HorizontalAlignment::CENTER)
            .width(area.size.x)
            .font_size(size)
            .modulate(color)
            .done();
    }

    pub fn paragraph(&self, area: Rect2, s: &str, size: i32, color: Color) {
        let size = size + 4;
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

    /// How many lines a paragraph takes at a width.
    pub fn lines(&self, s: &str, width: f32, size: i32) -> i32 {
        let size = size + 4;
        let line = self.body.get_height_ex().font_size(size).done();
        let all = self
            .body
            .get_multiline_string_size_ex(s)
            .width(width)
            .font_size(size)
            .done();
        (all.y / line).round() as i32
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
        self.jewel(at, 4., SELECTED);
    }

    pub fn button(&mut self, area: Rect2, label: &str, size: i32, hot: bool) {
        self.c.draw_rect(area, if hot { SELECTED } else { RAISED });
        self.outline(area, if hot { GOLD } else { LINE });
        self.center(area, label, size, if hot { LIGHT } else { INK });
    }
}
