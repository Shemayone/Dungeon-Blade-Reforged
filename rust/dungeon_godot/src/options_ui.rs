//! The options screen: text size, colours, the window, volumes, hints,
//! the art style and the keys, from the main menu. Changes take effect at once and are
//! saved when the screen is left.

use godot::classes::{Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::front::*;
use crate::game::Game;
use crate::settings::{self, Settings, BINDINGS, DISPLAYS, TEXT_SIZES, VOLUMES};

/// Rows of the left column before the keys.
const GENERAL: usize = 9;
/// Key rows in each of the two key columns.
const PER_COLUMN: usize = BINDINGS.len().div_ceil(2);
/// What a key row takes, so that every row stays above the foot line.
const KEY_ROW: f32 = 508. / PER_COLUMN as f32;
const ROWS: usize = GENERAL + BINDINGS.len() + 1;
const RESET: usize = ROWS - 1;

/// What a key did on the screen, for the game to act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Nothing,
    Changed,
    Close,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct OptionsUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    pub(crate) settings: Settings,
    selected: usize,
    /// Waiting for the key to give the selected action.
    waiting: bool,
    note: String,
}

#[godot_api]
impl IControl for OptionsUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            settings: Settings::default(),
            selected: 0,
            waiting: false,
            note: String::new(),
        }
    }

    fn draw(&mut self) {
        let mut p = Page::new(self.to_gd().upcast());
        p.window(PAGE);
        p.heading(56., 62., "Options", 34);
        p.rule(230., 51., 994.);
        p.window(rect(40., 96., 500., 516.));
        for row in 0..GENERAL {
            let area = self.row_rect(row);
            let hot = row == self.selected;
            if hot {
                p.c.draw_rect(area, SELECTED);
            }
            let (name, value) = self.general(row);
            p.text(area.position.x + 16., area.position.y + 31., name, 18, INK);
            let shown = format!("‹  {value}  ›");
            p.center(
                rect(area.position.x + 230., area.position.y, 220., area.size.y),
                &shown,
                18,
                if hot { GOLD } else { LIGHT },
            );
        }
        p.heading(590., 116., "Keys", 22);
        p.text(
            690.,
            115.,
            "Enter, then the new key.  Backspace puts one back.",
            14,
            FAINT,
        );
        for (n, (name, _)) in BINDINGS.iter().enumerate() {
            let row = GENERAL + n;
            let area = self.row_rect(row);
            let hot = row == self.selected;
            if hot {
                p.c.draw_rect(area, SELECTED);
            }
            p.text(area.position.x + 10., area.position.y + 19., name, 14, INK);
            let key = if hot && self.waiting {
                "press a key".to_string()
            } else {
                settings::key_name(self.settings.keys[n])
            };
            let moved = self.settings.keys[n] != BINDINGS[n].1;
            p.center(
                rect(area.position.x + 200., area.position.y, 110., area.size.y),
                &key,
                14,
                if hot && self.waiting {
                    GOLD
                } else if moved {
                    LIGHT
                } else {
                    FAINT
                },
            );
        }
        let reset = self.row_rect(RESET);
        p.button(reset, "Put every key back", 17, self.selected == RESET);
        p.rule(32., 650., 1216.);
        let help = if self.note.is_empty() {
            "↑ ↓  choose     ← →  change     Enter  set a key     Escape  back to the menu"
                .to_string()
        } else {
            self.note.clone()
        };
        p.center(rect(0., 660., 1280., 40.), &help, 16, INK);
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if self.waiting {
                return;
            }
            if let Some(row) = self.row_at(motion.get_position()) {
                if row != self.selected {
                    self.selected = row;
                    self.base_mut().queue_redraw();
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if !button.is_pressed() || self.waiting {
                return;
            }
            let Some(row) = self.row_at(button.get_position()) else {
                return;
            };
            self.selected = row;
            let step = if button.get_button_index() == MouseButton::RIGHT {
                -1
            } else {
                1
            };
            let outcome = if row < GENERAL {
                self.change(row, step)
            } else {
                self.press(Key::ENTER)
            };
            if outcome == Outcome::Changed {
                self.tell_the_game();
            }
            self.base_mut().queue_redraw();
        }
    }
}

#[godot_api]
impl OptionsUi {
    /// Deferred: the game is not to be bound while it calls in here.
    #[func]
    fn tell_now(&mut self) {
        if let Some(mut game) = self.game.clone() {
            let settings = self.settings.clone();
            game.bind_mut().settings_changed(settings);
        }
    }
}

impl OptionsUi {
    pub(crate) fn open(&mut self, settings: Settings) {
        self.settings = settings;
        self.selected = 0;
        self.waiting = false;
        self.note.clear();
        self.base_mut().set_visible(true);
        self.base_mut().queue_redraw();
    }

    fn tell_the_game(&mut self) {
        self.base_mut().call_deferred("tell_now", &[]);
    }

    fn row_rect(&self, row: usize) -> Rect2 {
        if row < GENERAL {
            return rect(56., 108. + row as f32 * 49., 468., 45.);
        }
        if row == RESET {
            return rect(56., 560., 468., 40.);
        }
        let n = row - GENERAL;
        let (col, i) = (n / PER_COLUMN, n % PER_COLUMN);
        rect(
            580. + col as f32 * 330.,
            128. + i as f32 * KEY_ROW,
            316.,
            KEY_ROW - 1.,
        )
    }

    fn row_at(&self, at: Vector2) -> Option<usize> {
        (0..ROWS).find(|r| self.row_rect(*r).contains_point(at))
    }

    /// A row of the left column: its name and its value.
    fn general(&self, row: usize) -> (&'static str, String) {
        let s = &self.settings;
        match row {
            0 => ("Text size", TEXT_SIZES[s.text].0.to_string()),
            1 => (
                "Colours",
                if s.contrast { "High contrast" } else { "Usual" }.to_string(),
            ),
            2 => ("Display", DISPLAYS[s.display].0.to_string()),
            3..=6 => (VOLUMES[row - 3].0, format!("{}", s.volume[row - 3])),
            7 => ("Hints", if s.hints { "On" } else { "Off" }.to_string()),
            _ => (
                "Art style",
                if s.old_art { "Old" } else { "New" }.to_string(),
            ),
        }
    }

    fn change(&mut self, row: usize, step: i32) -> Outcome {
        let s = &mut self.settings;
        let turn = |at: usize, len: usize| (at as i32 + step).rem_euclid(len as i32) as usize;
        match row {
            0 => s.text = turn(s.text, TEXT_SIZES.len()),
            1 => s.contrast = !s.contrast,
            2 => s.display = turn(s.display, DISPLAYS.len()),
            3..=6 => {
                let v = &mut s.volume[row - 3];
                *v = (*v as i32 + step).clamp(0, 10) as u8;
            }
            7 => s.hints = !s.hints,
            8 => s.old_art = !s.old_art,
            _ => return Outcome::Nothing,
        }
        Outcome::Changed
    }

    /// One key on the screen.
    pub(crate) fn key(&mut self, key: Key, echo: bool) -> Outcome {
        if echo && self.waiting {
            return Outcome::Nothing;
        }
        let outcome = self.press(key);
        if outcome == Outcome::Changed {
            self.tell_the_game();
        }
        self.base_mut().queue_redraw();
        outcome
    }

    fn press(&mut self, key: Key) -> Outcome {
        if self.waiting {
            self.waiting = false;
            if key == Key::ESCAPE {
                self.note = "The key stays as it was.".into();
                return Outcome::Nothing;
            }
            let n = self.selected - GENERAL;
            let had = self.settings.keys.iter().position(|k| *k == key);
            if !self.settings.bind(n, key) {
                self.note = format!(
                    "{} is kept for menus, the belt and the Use list.",
                    settings::key_name(key)
                );
                return Outcome::Nothing;
            }
            self.note = match had.filter(|o| *o != n) {
                Some(o) => format!(
                    "{} is now {}. {} takes {}.",
                    BINDINGS[n].0,
                    settings::key_name(key),
                    BINDINGS[o].0,
                    settings::key_name(self.settings.keys[o])
                ),
                None => format!("{} is now {}.", BINDINGS[n].0, settings::key_name(key)),
            };
            return Outcome::Changed;
        }
        self.note.clear();
        let key_row = (GENERAL..RESET).contains(&self.selected);
        match key {
            Key::ESCAPE | Key::F10 => Outcome::Close,
            Key::UP | Key::KP_8 => {
                self.selected = (self.selected + ROWS - 1) % ROWS;
                Outcome::Nothing
            }
            Key::DOWN | Key::KP_2 => {
                self.selected = (self.selected + 1) % ROWS;
                Outcome::Nothing
            }
            Key::LEFT | Key::RIGHT | Key::KP_4 | Key::KP_6 => {
                let step = if matches!(key, Key::LEFT | Key::KP_4) {
                    -1
                } else {
                    1
                };
                if self.selected < GENERAL {
                    return self.change(self.selected, step);
                }
                if key_row {
                    // Across between the two columns of keys.
                    let n = self.selected - GENERAL;
                    let across = (n + PER_COLUMN) % (2 * PER_COLUMN);
                    if across < BINDINGS.len() {
                        self.selected = GENERAL + across;
                    }
                }
                Outcome::Nothing
            }
            Key::ENTER | Key::KP_ENTER | Key::SPACE => {
                if self.selected < GENERAL {
                    self.change(self.selected, 1)
                } else if self.selected == RESET {
                    self.settings.keys = Settings::default().keys;
                    self.note = "Every key is back where it began.".into();
                    Outcome::Changed
                } else {
                    self.waiting = true;
                    Outcome::Nothing
                }
            }
            Key::BACKSPACE | Key::DELETE if key_row => {
                let n = self.selected - GENERAL;
                self.settings.unbind(n);
                self.note = format!(
                    "{} is back on {}.",
                    BINDINGS[n].0,
                    settings::key_name(BINDINGS[n].1)
                );
                Outcome::Changed
            }
            _ => Outcome::Nothing,
        }
    }

    /// For the scripted runs: a line about the screen.
    pub(crate) fn line(&self) -> String {
        format!(
            "selected {} waiting {} note {}",
            self.selected, self.waiting, self.note
        )
    }

    /// For the scripted runs: selects a row by its number.
    pub(crate) fn select(&mut self, row: usize) {
        self.selected = row.min(ROWS - 1);
        self.base_mut().queue_redraw();
    }
}
