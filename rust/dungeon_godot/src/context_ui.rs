//! The window a right click opens: what can be done with the thing under
//! the pointer, a line each, and under them what the chosen line does or
//! why it cannot be done now. It lies over the whole screen while it is
//! up, so a click anywhere else puts it away.
use dungeon_core::{Action, GridPos, Interaction, InteractionTarget, Item, ItemId};
use godot::classes::{
    Control, Font, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::front::{rect, Page, FAINT, GOLD, INK, LIGHT, RAISED, SELECTED, SIZE};
use crate::game::Game;
use crate::inventory_ui::draw_item;

const PAD: f32 = 16.0;
const HEAD: f32 = 50.0;
const ROW: f32 = 25.0;
const NOTE_LINE: f32 = 20.0;
/// How far the note is set in, clear of the corner ornaments.
const NOTE_IN: f32 = 10.0;
const LETTERS: i32 = 18;
const NOTE_LETTERS: i32 = 16;
const NARROW: f32 = 290.0;
const WIDE: f32 = 620.0;
/// Lines shown at once; a longer list goes by with the wheel.
const SHOWN: usize = 14;
const DIM: Color = Color::from_rgba8(116, 124, 118, 255);

/// What choosing a line does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pick {
    Interact(InteractionTarget, Interaction),
    Act(Action),
    Dig(GridPos),
    /// Off the open ground, back to the map of the country.
    Country,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Line {
    pub label: String,
    pub note: String,
    pub live: bool,
    pub pick: Pick,
}

impl From<dungeon_core::MenuLine> for Line {
    fn from(line: dungeon_core::MenuLine) -> Self {
        Self {
            label: line.label,
            note: line.note,
            live: line.live,
            pick: Pick::Act(line.act),
        }
    }
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct ContextUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    title: String,
    /// The thing the menu is about, when it is about one.
    pub(crate) item: Option<ItemId>,
    picture: Option<Item>,
    rows: Vec<Line>,
    chosen: usize,
    top: usize,
    area: Rect2,
    notes: usize,
}

#[godot_api]
impl IControl for ContextUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            title: String::new(),
            item: None,
            picture: None,
            rows: Vec::new(),
            chosen: 0,
            top: 0,
            area: Rect2::default(),
            notes: 0,
        }
    }

    fn draw(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        let mut p = Page::overlay(self.to_gd().upcast());
        p.window(self.area);
        let at = self.area.position;
        let mut left = at.x + PAD;
        if let Some(item) = &self.picture {
            let frame = rect(left, at.y + 11.0, 34.0, 34.0);
            p.c.draw_rect(frame, RAISED);
            draw_item(&mut p.c, &game.art, item, frame.grow(-2.0));
            left += 44.0;
        }
        p.c.draw_string_ex(&p.body, Vector2::new(left, at.y + 35.0), &self.title)
            .font_size(21)
            .width(self.area.end().x - left - PAD)
            .modulate(GOLD)
            .done();
        for (n, row) in self.rows.iter().enumerate().skip(self.top).take(SHOWN) {
            let line = self.row_rect(n);
            let chosen = n == self.chosen;
            if chosen {
                p.c.draw_rect(line, if row.live { SELECTED } else { RAISED });
            }
            let baseline = line.position.y + 18.0;
            if n < 9 {
                p.c.draw_string_ex(
                    &p.body,
                    Vector2::new(line.position.x + 6.0, baseline),
                    &(n + 1).to_string(),
                )
                .font_size(NOTE_LETTERS)
                .modulate(if row.live { FAINT } else { DIM })
                .done();
            }
            p.c.draw_string_ex(
                &p.body,
                Vector2::new(line.position.x + 24.0, baseline),
                &row.label,
            )
            .font_size(LETTERS)
            .width(line.size.x - 30.0)
            .modulate(match (row.live, chosen) {
                (false, _) => DIM,
                (true, true) => LIGHT,
                (true, false) => INK,
            })
            .done();
        }
        // There is more above or below than the window shows.
        let list = self.list_rect();
        for (more, y, dir) in [
            (self.top > 0, list.position.y - 5.0, -1.0),
            (
                self.top + SHOWN < self.rows.len(),
                list.end().y + 5.0,
                1.0_f32,
            ),
        ] {
            if more {
                let c = Vector2::new(list.center().x, y);
                let points = [
                    c + Vector2::new(-6.0, -3.0 * dir),
                    c + Vector2::new(6.0, -3.0 * dir),
                    c + Vector2::new(0.0, 4.0 * dir),
                ];
                p.c.draw_colored_polygon(&PackedVector2Array::from(&points[..]), GOLD);
            }
        }
        if self.notes > 0 {
            let y = list.end().y + 12.0;
            p.rule(at.x + PAD, y, self.area.size.x - PAD * 2.0);
            if let Some(row) = self.rows.get(self.chosen) {
                p.c.draw_multiline_string_ex(
                    &p.body,
                    Vector2::new(at.x + PAD + NOTE_IN, y + 24.0),
                    &row.note,
                )
                .width(self.note_width())
                .max_lines(self.notes as i32)
                .font_size(NOTE_LETTERS)
                .modulate(FAINT)
                .done();
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        self.base_mut().accept_event();
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(n) = self.row_at(motion.get_position()) {
                self.choose(n);
            }
            return;
        }
        let Ok(button) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        if !button.is_pressed() {
            return;
        }
        let at = button.get_position();
        match button.get_button_index() {
            MouseButton::WHEEL_UP => self.scroll(-1),
            MouseButton::WHEEL_DOWN => self.scroll(1),
            _ => match self.row_at(at) {
                Some(n) => self.pick(n),
                None if self.area.contains_point(at) => {}
                None => self.put_away(),
            },
        }
    }
}

impl ContextUi {
    /// Opens the window with its corner at `at`, or as near to it as the
    /// screen allows.
    pub(crate) fn show(
        &mut self,
        title: String,
        item: Option<(ItemId, Item)>,
        rows: Vec<Line>,
        at: Vector2,
    ) {
        self.title = title;
        (self.item, self.picture) = item.unzip();
        self.chosen = rows.iter().position(|r| r.live).unwrap_or(0);
        self.rows = rows;
        self.top = 0;
        let mut width = NARROW;
        self.notes = 0;
        if let Some(font) = self.base().get_theme_default_font() {
            let long = |s: &str, size: i32| font.get_string_size_ex(s).font_size(size).done().x;
            let title = long(&self.title, 21) + if self.item.is_some() { 44.0 } else { 0.0 };
            width = self
                .rows
                .iter()
                .map(|r| long(&r.label, LETTERS) + 34.0)
                .fold(title, f32::max)
                .clamp(NARROW, WIDE)
                + PAD * 2.0;
            // Room for the longest note, so the window holds still as
            // the pointer goes down the list.
            self.area.size.x = width;
            self.notes = self
                .rows
                .iter()
                .map(|r| lines(&font, &r.note, self.note_width()))
                .max()
                .unwrap_or(0);
        }
        let mut height = HEAD + self.rows.len().min(SHOWN) as f32 * ROW + PAD;
        if self.notes > 0 {
            height += 22.0 + self.notes as f32 * NOTE_LINE;
        } else {
            // The last row stays clear of the corner ornaments.
            height += NOTE_IN;
        }
        let size = Vector2::new(width, height);
        let most = SIZE - size - Vector2::splat(4.0);
        self.area = Rect2::new(
            Vector2::new(at.x.min(most.x).max(4.0), at.y.min(most.y).max(4.0)).round(),
            size,
        );
        self.base_mut().set_visible(true);
        self.base_mut().queue_redraw();
    }

    fn note_width(&self) -> f32 {
        self.area.size.x - (PAD + NOTE_IN) * 2.0
    }

    fn list_rect(&self) -> Rect2 {
        rect(
            self.area.position.x + PAD - 4.0,
            self.area.position.y + HEAD + 4.0,
            self.area.size.x - PAD * 2.0 + 8.0,
            self.rows.len().min(SHOWN) as f32 * ROW,
        )
    }

    fn row_rect(&self, n: usize) -> Rect2 {
        let list = self.list_rect();
        let y = list.position.y + (n as f32 - self.top as f32) * ROW;
        rect(list.position.x, y, list.size.x, ROW)
    }

    fn row_at(&self, at: Vector2) -> Option<usize> {
        let last = (self.top + SHOWN).min(self.rows.len());
        (self.top..last).find(|&n| self.row_rect(n).contains_point(at))
    }

    fn choose(&mut self, n: usize) {
        if n < self.rows.len() && n != self.chosen {
            self.chosen = n;
            self.top = self.top.clamp((n + 1).saturating_sub(SHOWN), n);
            self.base_mut().queue_redraw();
        }
    }

    fn scroll(&mut self, by: i32) {
        let last = self.rows.len().saturating_sub(SHOWN) as i32;
        self.top = (self.top as i32 + by).clamp(0, last) as usize;
        self.base_mut().queue_redraw();
    }

    /// A line that is barred stays where it is: its note says why.
    fn pick(&mut self, n: usize) {
        self.choose(n);
        if self.rows.get(n).is_some_and(|r| r.live) {
            if let Some(mut game) = self.game.clone() {
                game.call_deferred("context_pick", &[(n as i64).to_variant()]);
            }
        }
    }

    pub(crate) fn put_away(&mut self) {
        self.base_mut().set_visible(false);
    }

    /// The line's doing, and the window put away with it.
    pub(crate) fn take(&mut self, n: usize) -> Option<Pick> {
        let pick = self.rows.get(n).filter(|r| r.live)?.pick;
        self.put_away();
        Some(pick)
    }

    /// Arrows and Enter, or a line's number. The window keeps every key
    /// while it is up.
    pub(crate) fn key(&mut self, key: Key) {
        let n = self.rows.len();
        match key {
            Key::ESCAPE | Key::MENU => self.put_away(),
            Key::UP | Key::KP_8 => self.choose((self.chosen + n - 1) % n.max(1)),
            Key::DOWN | Key::KP_2 => self.choose((self.chosen + 1) % n.max(1)),
            Key::ENTER | Key::KP_ENTER | Key::SPACE => self.pick(self.chosen),
            _ => {
                let digit = key.ord() - Key::KEY_1.ord();
                if (0..9).contains(&digit) && (digit as usize) < n {
                    self.pick(digit as usize);
                }
            }
        }
    }

    /// The lines as text, for the test scripts.
    pub(crate) fn summary(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|r| format!("{}{}", if r.live { "" } else { "(x) " }, r.label))
            .collect();
        format!("{}: {}", self.title, rows.join(" | "))
    }

    /// The middle of the first line that starts so, for scripted clicks.
    pub(crate) fn point_of(&self, label: &str) -> Option<Vector2> {
        let n = self.rows.iter().position(|r| r.label.starts_with(label))?;
        Some(self.row_rect(n).center())
    }
}

/// How many lines a note takes at this width.
fn lines(font: &Gd<Font>, note: &str, width: f32) -> usize {
    if note.is_empty() {
        return 0;
    }
    let size = font
        .get_multiline_string_size_ex(note)
        .width(width)
        .font_size(NOTE_LETTERS)
        .done();
    let one = font.get_height_ex().font_size(NOTE_LETTERS).done();
    (size.y / one).round().max(1.0) as usize
}
