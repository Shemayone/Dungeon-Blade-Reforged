//! The main menu: continue the saved looter, begin a new one, read the
//! names of the fallen, or leave.

use dungeon_core::save::{Bones, Header};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::game::Game;

const INK: Color = Color::from_rgba(0.89, 0.86, 0.8, 1.0);
const FAINT: Color = Color::from_rgba(0.62, 0.58, 0.52, 1.0);
const GOLD: Color = Color::from_rgba(0.81, 0.67, 0.35, 1.0);
const PANEL: Color = Color::from_rgba(0.16, 0.12, 0.12, 1.0);
const RAISED: Color = Color::from_rgba(0.26, 0.19, 0.18, 1.0);
const DULL: Color = Color::from_rgba(0.2, 0.17, 0.17, 1.0);
const BLOOD: Color = Color::from_rgba(0.72, 0.3, 0.26, 1.0);

const LEFT: f32 = 96.0;
const TOP: f32 = 236.0;
const ROW_W: f32 = 420.0;
const ROW_H: f32 = 44.0;
const ROW_GAP: f32 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Continue,
    NewLooter,
    Fallen,
    Quit,
}

const ENTRIES: [Entry; 4] = [
    Entry::Continue,
    Entry::NewLooter,
    Entry::Fallen,
    Entry::Quit,
];

#[derive(GodotClass)]
#[class(base=Control)]
pub struct MenuUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    /// The saved game, if there is one.
    saved: Option<Header>,
    bones: Vec<Bones>,
    /// Something went wrong reading the save.
    trouble: String,
    selected: Entry,
    show_fallen: bool,
}

#[godot_api]
impl IControl for MenuUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            saved: None,
            bones: Vec::new(),
            trouble: String::new(),
            selected: Entry::NewLooter,
            show_fallen: false,
        }
    }

    fn draw(&mut self) {
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, col: Color| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at, s)
                    .font_size(size)
                    .modulate(col)
                    .done();
            }
        };
        let size = self.base().get_size();
        c.draw_rect(
            Rect2::new(Vector2::ZERO, size),
            Color::from_rgba(0.07, 0.055, 0.06, 1.0),
        );
        // A low mound against the sky, as a mark.
        let ground = size.y - 96.0;
        c.draw_rect(
            Rect2::new(Vector2::new(0.0, ground), Vector2::new(size.x, 96.0)),
            Color::from_rgba(0.1, 0.085, 0.08, 1.0),
        );
        for i in 0..48 {
            let t = i as f32 / 47.0;
            let x = size.x - 520.0 + t * 400.0;
            let h = (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt() * 120.0;
            c.draw_rect(
                Rect2::new(Vector2::new(x, ground - h), Vector2::new(9.0, h)),
                Color::from_rgba(0.13, 0.11, 0.1, 1.0),
            );
        }
        c.draw_rect(
            Rect2::new(
                Vector2::new(size.x - 338.0, ground - 44.0),
                Vector2::new(36.0, 44.0),
            ),
            Color::from_rgba(0.03, 0.025, 0.03, 1.0),
        );

        text(&mut c, Vector2::new(LEFT, 128.0), "DUNGEON BLADE", 56, GOLD);
        text(
            &mut c,
            Vector2::new(LEFT + 2.0, 164.0),
            "The dead were buried with their riches. The living come for them.",
            17,
            FAINT,
        );

        for (i, entry) in ENTRIES.into_iter().enumerate() {
            let rect = row(i);
            let live = self.live(entry);
            let hot = self.selected == entry && live;
            c.draw_rect(
                rect,
                if hot {
                    GOLD
                } else if live {
                    RAISED
                } else {
                    DULL
                },
            );
            c.draw_rect_ex(rect, if live { GOLD } else { FAINT })
                .filled(false)
                .width(1.0)
                .done();
            let col = if hot {
                PANEL
            } else if live {
                INK
            } else {
                FAINT
            };
            text(
                &mut c,
                rect.position + Vector2::new(16.0, 29.0),
                self.label(entry),
                20,
                col,
            );
        }

        let mut y = TOP + 4.0 * (ROW_H + ROW_GAP) + 24.0;
        let saved_line = match &self.saved {
            Some(h) if h.dead_of.is_some() => format!("{}.", h.line()),
            Some(h) => format!("Saved: {}.", h.line()),
            None => "No looter has set out yet.".to_string(),
        };
        let dead = self.saved.as_ref().is_some_and(|h| h.dead_of.is_some());
        text(
            &mut c,
            Vector2::new(LEFT, y),
            &saved_line,
            16,
            if dead { BLOOD } else { INK },
        );
        y += 24.0;
        if self.can_continue() {
            text(
                &mut c,
                Vector2::new(LEFT, y),
                "A new looter takes the place of the saved one.",
                14,
                FAINT,
            );
            y += 22.0;
        }
        if !self.trouble.is_empty() {
            text(&mut c, Vector2::new(LEFT, y), &self.trouble, 15, BLOOD);
        }
        text(
            &mut c,
            Vector2::new(LEFT, size.y - 36.0),
            "Up and Down choose, Enter confirms. The game saves by itself: on the stairs, every 300 turns, and when you leave.",
            14,
            FAINT,
        );

        if self.show_fallen {
            let x = LEFT + ROW_W + 64.0;
            text(&mut c, Vector2::new(x, TOP + 22.0), "The fallen", 22, GOLD);
            let mut y = TOP + 54.0;
            for b in self.bones.iter().rev().take(12) {
                text(
                    &mut c,
                    Vector2::new(x, y),
                    &format!("{}, day {}, turn {}", b.name, b.day, b.turn),
                    16,
                    INK,
                );
                y += 20.0;
                let carried = if b.carried.is_empty() {
                    "carrying nothing".to_string()
                } else {
                    format!("carrying {} things", b.carried.len())
                };
                text(
                    &mut c,
                    Vector2::new(x + 14.0, y),
                    &format!("{}, {carried}", b.cause),
                    14,
                    FAINT,
                );
                y += 26.0;
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(entry) = self.entry_at(motion.get_position()) {
                if entry != self.selected && self.live(entry) {
                    self.selected = entry;
                    self.base_mut().queue_redraw();
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if button.is_pressed() && button.get_button_index() == MouseButton::LEFT {
                if let Some(entry) = self.entry_at(button.get_position()) {
                    if self.live(entry) {
                        self.selected = entry;
                        self.base_mut().call_deferred("choose_now", &[]);
                    }
                }
            }
        }
    }
}

#[godot_api]
impl MenuUi {
    /// Acts on the selected entry. Deferred, because it calls back into
    /// the game.
    #[func]
    pub(crate) fn choose_now(&mut self) {
        let entry = self.selected;
        if entry == Entry::Fallen {
            self.show_fallen = !self.show_fallen;
            self.base_mut().queue_redraw();
            return;
        }
        if let Some(mut game) = self.game.clone() {
            if let Some(trouble) = game.bind_mut().menu_chosen(entry) {
                self.trouble = trouble;
                self.base_mut().queue_redraw();
            }
        }
    }
}

fn row(i: usize) -> Rect2 {
    Rect2::new(
        Vector2::new(LEFT, TOP + i as f32 * (ROW_H + ROW_GAP)),
        Vector2::new(ROW_W, ROW_H),
    )
}

impl MenuUi {
    /// Shows what is saved, with the best choice selected.
    pub(crate) fn open(&mut self, saved: Option<Header>, bones: Vec<Bones>, trouble: String) {
        self.saved = saved;
        self.bones = bones;
        self.trouble = trouble;
        self.show_fallen = false;
        self.selected = if self.can_continue() {
            Entry::Continue
        } else {
            Entry::NewLooter
        };
        self.base_mut().queue_redraw();
    }

    fn can_continue(&self) -> bool {
        self.saved.as_ref().is_some_and(|h| h.dead_of.is_none())
    }

    fn live(&self, entry: Entry) -> bool {
        match entry {
            Entry::Continue => self.can_continue(),
            Entry::Fallen => !self.bones.is_empty(),
            Entry::NewLooter | Entry::Quit => true,
        }
    }

    fn label(&self, entry: Entry) -> &'static str {
        match entry {
            Entry::Continue => "Continue",
            Entry::NewLooter => "New looter",
            Entry::Fallen => "The fallen",
            Entry::Quit => "Quit",
        }
    }

    fn entry_at(&self, at: Vector2) -> Option<Entry> {
        ENTRIES
            .into_iter()
            .enumerate()
            .find(|(i, _)| row(*i).contains_point(at))
            .map(|(_, e)| e)
    }

    /// Moves the selection to the next live entry.
    pub(crate) fn cycle(&mut self, step: i32) {
        let n = ENTRIES.len() as i32;
        let mut i = ENTRIES
            .iter()
            .position(|e| *e == self.selected)
            .unwrap_or(0) as i32;
        for _ in 0..n {
            i = (i + step).rem_euclid(n);
            if self.live(ENTRIES[i as usize]) {
                self.selected = ENTRIES[i as usize];
                break;
            }
        }
        self.base_mut().queue_redraw();
    }
}
