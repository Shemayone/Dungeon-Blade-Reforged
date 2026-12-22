//! Dealing with one of the camp's people: what they offer, what they
//! will pay for what you carry, and what your silver comes to.

use dungeon_core::{Action, Trader};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::game::Game;

use crate::front::{dialog, FAINT, GOLD, INK, SELECTED};
const GOOD: Color = Color::from_rgba(0.56, 0.74, 0.5, 1.0);

pub(crate) const SIZE: Vector2 = Vector2::new(590.0, 420.0);
const PAD: f32 = 24.0;
const LIST_TOP: f32 = 92.0;
const ROW_H: f32 = 22.0;
/// Rows shown at once; the list scrolls with the selection. Under them
/// is room for three lines of what the chosen row is.
const SHOWN: usize = 11;
const NOTE_LINES: i32 = 3;

/// One thing that can be done here.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub label: String,
    /// "12 silver", "pays 30", or nothing.
    pub price: String,
    pub note: String,
    pub live: bool,
    /// Silver comes to the looter rather than leaving them.
    pub pays: bool,
    /// What choosing the row does.
    pub act: Action,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct CampUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    trader: Option<Trader>,
    /// The list is what can be said to a gang, not a trader's wares.
    talk: bool,
    title: String,
    place: String,
    /// What the looter has to spend.
    means: String,
    rows: Vec<Row>,
    selected: usize,
    /// The trader also has a counter of goods, a Tab away.
    pub(crate) counter: bool,
    /// What the trader says when there is nothing on the list.
    pub(crate) quiet: String,
}

impl CampUi {
    /// The rows as text, for the playtest driver.
    pub(crate) fn qa_rows(&self) -> String {
        self.rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                format!(
                    "{i:>2} {}{} | {} | {}\n",
                    if r.live { "" } else { "(x) " },
                    r.label,
                    r.price,
                    r.note
                )
            })
            .collect()
    }
    /// Chooses the first row whose label holds `label`, for the playtest driver.
    pub(crate) fn qa_select(&mut self, label: &str) -> bool {
        match self.rows.iter().position(|r| r.label.contains(label)) {
            Some(i) => {
                self.selected = i;
                true
            }
            None => false,
        }
    }
}

#[godot_api]
impl IControl for CampUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            trader: None,
            talk: false,
            title: String::new(),
            place: String::new(),
            means: String::new(),
            rows: Vec::new(),
            selected: 0,
            counter: false,
            quiet: String::new(),
        }
    }

    fn draw(&mut self) {
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, col: Color| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at, s)
                    .font_size(size + 4)
                    .modulate(col)
                    .done();
            }
        };
        let right = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, col: Color| {
            if let Some(font) = &font {
                let w = font.get_string_size_ex(s).font_size(size + 4).done().x;
                c.draw_string_ex(font, at - Vector2::new(w, 0.0), s)
                    .font_size(size + 4)
                    .modulate(col)
                    .done();
            }
        };
        let all = Rect2::new(Vector2::ZERO, SIZE);
        c.draw_style_box(&dialog(&self.base()), all);

        text(&mut c, Vector2::new(PAD, 36.0), &self.title, 22, GOLD);
        if self.talk {
            // What the looter makes of them, on a line of its own.
            text(&mut c, Vector2::new(PAD, 85.0), &self.place, 13, FAINT);
        } else {
            right(
                &mut c,
                Vector2::new(SIZE.x - PAD, 35.0),
                &self.place,
                14,
                FAINT,
            );
        }
        text(&mut c, Vector2::new(PAD, 56.0), &self.means, 15, INK);
        c.draw_line(
            Vector2::new(PAD, 68.0),
            Vector2::new(SIZE.x - PAD, 68.0),
            FAINT,
        );

        if self.rows.is_empty() {
            text(
                &mut c,
                Vector2::new(PAD, LIST_TOP + 18.0),
                if self.quiet.is_empty() {
                    "Nothing to be done here today."
                } else {
                    &self.quiet
                },
                16,
                FAINT,
            );
        }
        let first = self.first_shown();
        for (n, row) in self.rows.iter().enumerate().skip(first).take(SHOWN) {
            let rect = row_rect(n - first);
            let hot = n == self.selected;
            if hot {
                c.draw_rect(rect, SELECTED);
                c.draw_rect_ex(rect, GOLD).filled(false).width(1.0).done();
            }
            let col = if !row.live {
                FAINT
            } else if hot {
                GOLD
            } else {
                INK
            };
            text(
                &mut c,
                rect.position + Vector2::new(8.0, 16.0),
                &row.label,
                15,
                col,
            );
            let price_col = if !row.live {
                FAINT
            } else if row.pays {
                GOOD
            } else {
                col
            };
            right(
                &mut c,
                rect.position + Vector2::new(rect.size.x - 8.0, 16.0),
                &row.price,
                15,
                price_col,
            );
        }
        // More above or below than fits.
        let foot = LIST_TOP + SHOWN as f32 * ROW_H;
        if self.rows.len() > SHOWN {
            let more = format!(
                "{} to {} of {}",
                first + 1,
                (first + SHOWN).min(self.rows.len()),
                self.rows.len()
            );
            right(
                &mut c,
                Vector2::new(SIZE.x - PAD, foot + 16.0),
                &more,
                13,
                FAINT,
            );
        }
        if let (Some(row), Some(font)) = (self.rows.get(self.selected), &font) {
            // Long notes fold; the count of rows keeps the right-hand end
            // of the first line.
            c.draw_multiline_string_ex(font, Vector2::new(PAD, foot + 16.0), &row.note)
                .width(SIZE.x - 2.0 * PAD - if self.rows.len() > SHOWN { 96.0 } else { 0.0 })
                .font_size(16)
                .max_lines(NOTE_LINES)
                .modulate(INK)
                .done();
        }
        text(
            &mut c,
            Vector2::new(PAD, SIZE.y - 18.0),
            if self.talk && self.title == "Journal" {
                "Up and Down turn the pages   Esc: close it"
            } else if self.talk
                && (self.title == dungeon_core::spells::line("title")
                    || self.title == "Gathering and making")
            {
                "Up and Down choose   Enter or click: begin it   Esc: leave it"
            } else if self.talk {
                "Up and Down choose   Enter or click: say it   Esc: say nothing yet"
            } else if self.counter {
                "Up and Down choose   Enter or click: deal   Tab: over the counter   Esc: walk away"
            } else {
                "Up and Down choose   Enter or click: deal   Esc: walk away"
            },
            13,
            FAINT,
        );
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(n) = self.row_at(motion.get_position()) {
                if n != self.selected {
                    self.selected = n;
                    self.base_mut().queue_redraw();
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if !button.is_pressed() {
                return;
            }
            match button.get_button_index() {
                MouseButton::LEFT => {
                    if let Some(n) = self.row_at(button.get_position()) {
                        self.selected = n;
                        self.base_mut().queue_redraw();
                        // Deferred: the game comes back here to redraw
                        // the list.
                        if let Some(mut game) = self.game.clone() {
                            game.call_deferred("camp_deal_now", &[]);
                        }
                    }
                }
                MouseButton::WHEEL_UP => self.cycle(-1),
                MouseButton::WHEEL_DOWN => self.cycle(1),
                _ => {}
            }
        }
    }
}

fn row_rect(shown: usize) -> Rect2 {
    Rect2::new(
        Vector2::new(PAD, LIST_TOP + shown as f32 * ROW_H),
        Vector2::new(SIZE.x - 2.0 * PAD, ROW_H),
    )
}

impl CampUi {
    /// Shows a trader's list. The selection stays where it was when the
    /// same trader's list is shown again after a deal.
    pub(crate) fn show(
        &mut self,
        trader: Option<Trader>,
        title: String,
        place: String,
        means: String,
        rows: Vec<Row>,
    ) {
        if self.trader != trader || self.talk != trader.is_none() {
            self.selected = 0;
        }
        self.trader = trader;
        self.talk = trader.is_none();
        self.title = title;
        self.place = place;
        self.means = means;
        self.rows = rows;
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
        self.base_mut().queue_redraw();
    }

    pub(crate) fn close(&mut self) {
        self.trader = None;
        self.talk = false;
        self.rows.clear();
    }

    pub(crate) fn trader(&self) -> Option<Trader> {
        self.trader
    }

    /// Whether the list is what can be said to a gang.
    /// The first row that can be taken whose label has `part` in it,
    /// chosen: for the scripts.
    pub(crate) fn choose_containing(&mut self, part: &str) -> bool {
        match self
            .rows
            .iter()
            .position(|r| r.live && r.label.contains(part))
        {
            Some(n) => {
                self.selected = n;
                true
            }
            None => false,
        }
    }

    pub(crate) fn talking(&self) -> bool {
        self.talk
    }

    /// The row whose label begins with `label`, chosen: for the scripts.
    pub(crate) fn choose(&mut self, label: &str) -> bool {
        match self.rows.iter().position(|r| r.label.starts_with(label)) {
            Some(n) => {
                self.selected = n;
                true
            }
            None => false,
        }
    }

    /// What the row under the selection does, if it can be done now.
    pub(crate) fn chosen(&self) -> Option<Result<Action, String>> {
        let row = self.rows.get(self.selected)?;
        Some(if row.live {
            Ok(row.act)
        } else {
            Err(row.note.clone())
        })
    }

    pub(crate) fn cycle(&mut self, step: i32) {
        if self.rows.is_empty() {
            return;
        }
        let last = self.rows.len() as i32 - 1;
        let at = self.selected as i32 + step;
        // One step past either end comes round; a page stops at it.
        self.selected = if step.abs() > 1 {
            at.clamp(0, last)
        } else {
            at.rem_euclid(last + 1)
        } as usize;
        self.base_mut().queue_redraw();
    }

    fn first_shown(&self) -> usize {
        if self.rows.len() <= SHOWN {
            return 0;
        }
        self.selected
            .saturating_sub(SHOWN / 2)
            .min(self.rows.len() - SHOWN)
    }

    fn row_at(&self, at: Vector2) -> Option<usize> {
        let first = self.first_shown();
        (0..SHOWN.min(self.rows.len() - first.min(self.rows.len())))
            .find(|n| row_rect(*n).contains_point(at))
            .map(|n| n + first)
    }
}
