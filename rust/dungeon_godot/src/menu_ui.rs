//! The opening film, title, names of the fallen and walk to the barrows.
use dungeon_core::save::{Bones, Header};
use godot::classes::{
    Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion, Texture2D,
    VideoStream, VideoStreamPlayer,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::art::old_art;
use crate::front::*;
use crate::game::Game;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Continue,
    NewLooter,
    Fallen,
    Prologue,
    Options,
    Quit,
}

const ENTRIES: [(Entry, &str); 6] = [
    (Entry::Continue, "Continue"),
    (Entry::NewLooter, "New looter"),
    (Entry::Fallen, "The fallen"),
    (Entry::Prologue, "Prologue"),
    (Entry::Options, "Options"),
    (Entry::Quit, "Quit"),
];

#[derive(Clone, Copy)]
enum Film {
    Chronicle,
    Audience,
}

const FILMS: [Film; 2] = [Film::Chronicle, Film::Audience];
const SCENE_FRAMES: f32 = 4.0;
/// The painting has more, so that the torch burns smoothly.
const PAINTING_FRAMES: f32 = 64.0;
const PAINTING_FPS: f32 = 24.0;
/// Frames side by side in a sheet; longer ones go on in the next row.
const SHEET_ACROSS: f32 = 8.0;
const SPLASH_FPS: f64 = 20.;
const SPLASH_CELL: i32 = 160;

/// How far the list of films stands from its place in the old menu.
fn films_moved() -> (f32, f32) {
    if old_art() {
        (0., 0.)
    } else {
        (-64., 22.)
    }
}

enum Screen {
    Splash { sheet: Gd<Texture2D>, elapsed: f64 },
    Title,
    Films,
    Prologue(Gd<VideoStreamPlayer>),
    Fallen,
    Trail(String, &'static str),
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct MenuUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    saved: Option<Header>,
    bones: Vec<Bones>,
    trouble: String,
    selected: usize,
    screen: Screen,
    scene_time: f32,
    vault: OnReady<Gd<Texture2D>>,
    moor: OnReady<Gd<Texture2D>>,
    logo: OnReady<Gd<Texture2D>>,
    /// The painting behind the menu and the words over it; the vault and
    /// the logo are the old ones, kept for the old art style.
    painting: OnReady<Gd<Texture2D>>,
    words: OnReady<Gd<Texture2D>>,
    pointer: OnReady<Gd<Texture2D>>,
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
            selected: 0,
            screen: Screen::Title,
            scene_time: 0.0,
            vault: OnReady::from_loaded("res://front/vault.webp"),
            moor: OnReady::from_loaded("res://front/moor.webp"),
            logo: OnReady::from_loaded("res://front/title.webp"),
            painting: OnReady::from_loaded("res://front/title_scene.webp"),
            words: OnReady::from_loaded("res://front/title_words.webp"),
            pointer: OnReady::from_loaded("res://art/ui/pointer.png"),
        }
    }

    fn process(&mut self, delta: f64) {
        if !self.base().is_visible_in_tree() || matches!(self.screen, Screen::Fallen) {
            return;
        }
        if let Screen::Splash { sheet, elapsed } = &mut self.screen {
            let before = (*elapsed * SPLASH_FPS) as i32;
            *elapsed += delta;
            let frame = (*elapsed * SPLASH_FPS) as i32;
            let count = (sheet.get_width() / SPLASH_CELL) * (sheet.get_height() / SPLASH_CELL);
            if frame >= count {
                self.dismiss();
            } else if frame != before {
                self.base_mut().queue_redraw();
            }
            return;
        }
        if let Screen::Prologue(player) = &self.screen {
            if !player.is_playing() {
                self.dismiss();
            }
            return;
        }
        let at_title = matches!(self.screen, Screen::Title | Screen::Films);
        let (frame_time, frames) = match (at_title, old_art()) {
            (true, false) => (1. / PAINTING_FPS, PAINTING_FRAMES),
            (true, true) => (0.28, SCENE_FRAMES),
            (false, _) => (0.15, SCENE_FRAMES),
        };
        let old_frame = self.scene_time.floor();
        self.scene_time = (self.scene_time + delta as f32 / frame_time) % frames;
        if old_frame != self.scene_time.floor() {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let mut p = Page::new(self.to_gd().upcast());
        match &self.screen {
            Screen::Splash { sheet, elapsed } => {
                let frame = (elapsed * SPLASH_FPS) as i32;
                let columns = sheet.get_width() / SPLASH_CELL;
                let cell = SPLASH_CELL as f32;
                let x = (frame % columns) as f32 * cell;
                let y = (frame / columns) as f32 * cell;
                p.c.draw_texture_rect_region(
                    sheet,
                    rect(320., 40., 640., 640.),
                    rect(x, y, cell, cell),
                );
            }
            Screen::Title | Screen::Films => self.title(&mut p),
            Screen::Fallen => self.fallen(&mut p),
            Screen::Prologue(player) => {
                p.c.draw_rect(PAGE, Color::BLACK);
                // Only the 4:3 film leaves room beside the picture.
                if player.get_position().x > 0. {
                    p.center(rect(1120., 672., 160., 32.), "Esc to skip", 15, FAINT);
                }
            }
            Screen::Trail(name, stage) => {
                self.scene(&mut p, &self.moor, SCENE_FRAMES, rect(0., 0., 1280., 496.));
                p.window(rect(16., 496., 1248., 208.));
                p.center(
                    rect(60., 521., 1160., 46.),
                    "The road to the barrows",
                    31,
                    GOLD,
                );
                p.rule(435., 579., 410.);
                p.c.draw_string_ex(
                    &p.body,
                    Vector2::new(100., 616.),
                    &format!("{name} packs by lamplight."),
                )
                .alignment(godot::global::HorizontalAlignment::CENTER)
                .width(1080.)
                .font_size(18)
                .modulate(INK)
                .done();
                p.center(rect(0., 636., 1280., 38.), &format!("{stage}…"), 18, GOLD);
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(entry) = self.entry_at(motion.get_position()) {
                if entry != self.selected {
                    self.selected = entry;
                    self.base_mut().queue_redraw();
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if button.is_pressed() && button.get_button_index() == MouseButton::LEFT {
                if let Some(entry) = self.entry_at(button.get_position()) {
                    self.selected = entry;
                    self.base_mut().call_deferred("choose_now", &[]);
                } else if !matches!(self.screen, Screen::Films) {
                    self.dismiss();
                }
            }
        }
    }
}

#[godot_api]
impl MenuUi {
    /// Deferred because Continue and New looter call back into Game.
    #[func]
    fn choose_now(&mut self) {
        if !self.base().is_visible() {
            return;
        }
        if matches!(self.screen, Screen::Films) {
            let film = FILMS.get(self.selected).copied();
            self.dismiss();
            if let Some(film) = film {
                self.play_film(film);
            }
            return;
        }
        if !matches!(self.screen, Screen::Title) {
            return;
        }
        match self.entries()[self.selected].0 {
            Entry::Fallen => self.screen = Screen::Fallen,
            Entry::Prologue => {
                self.screen = Screen::Films;
                self.selected = 0;
            }
            entry => {
                if let Some(mut game) = self.game.clone() {
                    if let Some(trouble) = game.bind_mut().menu_chosen(entry) {
                        self.trouble = trouble;
                    }
                }
            }
        }
        self.base_mut().queue_redraw();
    }
}

impl MenuUi {
    pub(crate) fn open(&mut self, saved: Option<Header>, bones: Vec<Bones>, trouble: String) {
        self.saved = saved;
        self.bones = bones;
        self.trouble = trouble;
        self.screen = Screen::Title;
        self.selected = 0;
        self.base_mut().queue_redraw();
    }

    pub(crate) fn intro(&mut self) {
        // Only startup owns the atlas. Release it before decoding the film.
        if let Ok(sheet) = try_load::<Texture2D>("res://front/lich.png") {
            self.screen = Screen::Splash { sheet, elapsed: 0. };
            self.base_mut().queue_redraw();
        } else {
            self.play_film(Film::Audience);
        }
    }

    pub(crate) fn skip_intro(&mut self) {
        // The scripted drivers want the title without starting a decoder.
        if matches!(self.screen, Screen::Splash { .. }) {
            self.screen = Screen::Title;
            self.base_mut().queue_redraw();
        } else {
            self.dismiss();
        }
    }

    fn play_film(&mut self, film: Film) {
        let (path, frame) = match film {
            Film::Chronicle => ("res://front/hollowmoor.ogv", PAGE),
            Film::Audience => ("res://front/dunmere.ogv", rect(160., 0., 960., 720.)),
        };
        let Ok(stream) = try_load::<VideoStream>(path) else {
            godot_warn!("Could not load {path}, continuing to the title.");
            return;
        };
        let mut player = VideoStreamPlayer::new_alloc();
        player.set_stream(&stream);
        player.set_bus("Voices");
        player.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        player.set_expand(true);
        player.set_size(frame.size);
        player.set_position(frame.position);
        self.base_mut().add_child(&player);
        player.play();
        self.screen = Screen::Prologue(player);
        self.base_mut().queue_redraw();
    }

    pub(crate) fn showing_intro(&self) -> bool {
        matches!(self.screen, Screen::Splash { .. } | Screen::Prologue(_))
    }

    pub(crate) fn trail(&mut self, name: &str, stage: &'static str) {
        if self.base().is_visible()
            && matches!(&self.screen, Screen::Trail(_, old) if *old == stage)
        {
            return;
        }
        self.screen = Screen::Trail(name.into(), stage);
        self.base_mut().set_visible(true);
        self.base_mut().queue_redraw();
    }

    fn dismiss(&mut self) {
        match &mut self.screen {
            Screen::Splash { .. } => {
                self.screen = Screen::Title;
                self.play_film(Film::Audience);
                self.base_mut().queue_redraw();
                return;
            }
            Screen::Prologue(player) => {
                player.stop();
                player.queue_free();
            }
            Screen::Films => {
                self.selected = self
                    .entries()
                    .iter()
                    .position(|(e, _)| *e == Entry::Prologue)
                    .unwrap();
            }
            Screen::Fallen => {}
            _ => return,
        }
        self.screen = Screen::Title;
        self.base_mut().queue_redraw();
    }

    fn entries(&self) -> &'static [(Entry, &'static str)] {
        if self.saved.as_ref().is_some_and(|h| h.dead_of.is_none()) {
            &ENTRIES
        } else {
            &ENTRIES[1..]
        }
    }

    fn row_count(&self) -> usize {
        match self.screen {
            Screen::Title => self.entries().len(),
            Screen::Films => FILMS.len() + 1, // Back
            _ => 0,
        }
    }

    fn row(&self, i: usize) -> Rect2 {
        if matches!(self.screen, Screen::Films) {
            let (dx, dy) = films_moved();
            return if i == FILMS.len() {
                rect(112. + dx, 563. + dy, 354., 44.)
            } else {
                rect(104. + dx, 390. + dy + i as f32 * 68., 370., 64.)
            };
        }
        if !old_art() {
            let top = if self.entries().len() == ENTRIES.len() {
                362.
            } else {
                386.
            };
            return rect(40., top + i as f32 * 48., 380., 44.);
        }
        let top = if self.entries().len() == ENTRIES.len() {
            322.
        } else {
            340.
        };
        rect(112., top + i as f32 * 44., 354., 40.)
    }

    fn entry_at(&self, at: Vector2) -> Option<usize> {
        (0..self.row_count()).find(|&i| self.row(i).contains_point(at))
    }

    pub(crate) fn key(&mut self, key: Key, echo: bool) {
        let count = self.row_count();
        if count == 0 || (matches!(self.screen, Screen::Films) && key == Key::ESCAPE) {
            if !echo && matches!(key, Key::ESCAPE | Key::ENTER | Key::KP_ENTER | Key::SPACE) {
                self.dismiss();
            }
            return;
        }
        let step = match key {
            Key::UP | Key::KP_8 => count - 1,
            Key::DOWN | Key::KP_2 => 1,
            Key::ENTER | Key::KP_ENTER if !echo => {
                self.base_mut().call_deferred("choose_now", &[]);
                return;
            }
            _ => return,
        };
        self.selected = (self.selected + step) % count;
        self.base_mut().queue_redraw();
    }

    /// One frame of a sheet of `frames`, at 4x on the 1280x720 page.
    fn scene(&self, p: &mut Page, strip: &Gd<Texture2D>, frames: f32, dest: Rect2) {
        let across = frames.min(SHEET_ACROSS);
        let width = strip.get_width() as f32 / across;
        let height = strip.get_height() as f32 / (frames / across).ceil();
        // The time may be a longer sheet's until the next step.
        let frame = self.scene_time.floor() % frames;
        let src = rect(
            (frame % across) * width,
            (frame / across).floor() * height,
            width,
            height,
        );
        p.c.draw_texture_rect_region(strip, dest, src);
    }

    /// The painting fills the page, and the menu stands in its dark side.
    fn title(&self, p: &mut Page) {
        if old_art() {
            return self.old_title(p);
        }
        self.scene(p, &self.painting, PAINTING_FRAMES, PAGE);
        self.scene(p, &self.words, PAINTING_FRAMES, rect(32., 20., 608., 304.));
        p.center(
            rect(1060., 690., 214., 24.),
            &crate::version_label(),
            14,
            FAINT,
        );
        if matches!(self.screen, Screen::Films) {
            self.films(p);
            return;
        }
        for (i, &(_, label)) in self.entries().iter().enumerate() {
            let row = self.row(i);
            let hot = i == self.selected;
            if hot {
                p.c.draw_rect(row, SELECTED);
                p.c.draw_texture_rect(
                    &*self.pointer,
                    rect(row.position.x + 14., row.position.y + 13., 58., 18.),
                    false,
                );
            }
            p.text(
                row.position.x + 88.,
                row.position.y + 33.,
                label,
                32,
                if hot { GOLD } else { INK },
            );
        }
        // Clear of the last entry, which reaches this far with a save.
        let area = rect(40., 692., 600., 28.);
        if !self.trouble.is_empty() {
            p.paragraph(area, &self.trouble, 14, GOLD);
        } else if let Some(h) = &self.saved {
            p.paragraph(area, &h.line(), 18, GOLD);
        }
    }

    fn old_title(&self, p: &mut Page) {
        p.window(PAGE);
        self.scene(p, &self.vault, SCENE_FRAMES, rect(572., 12., 696., 696.));
        p.c.draw_texture_rect(&*self.logo, rect(42., 74., 498., 192.), false);
        p.center(
            rect(42., 268., 498., 28.),
            &crate::version_label(),
            15,
            FAINT,
        );
        p.window(rect(76., 308., 428., 342.));
        if matches!(self.screen, Screen::Films) {
            self.films(p);
            return;
        }
        for (i, &(_, label)) in self.entries().iter().enumerate() {
            let row = self.row(i);
            let hot = i == self.selected;
            if hot {
                p.c.draw_rect(row, SELECTED);
                p.c.draw_texture_rect(
                    &*self.pointer,
                    rect(row.position.x + 27., row.position.y + 13., 58., 18.),
                    false,
                );
            }
            p.center(row, label, 32, if hot { GOLD } else { INK });
        }
        if !self.trouble.is_empty() {
            p.paragraph(rect(104., 588., 370., 40.), &self.trouble, 14, GOLD);
        } else if let Some(h) = &self.saved {
            p.c.draw_multiline_string_ex(&p.body, Vector2::new(99., 594.), &h.line())
                .alignment(godot::global::HorizontalAlignment::CENTER)
                .width(382.)
                .max_lines(2)
                .font_size(18)
                .modulate(GOLD)
                .done();
        } else {
            p.rule(158., 592., 264.);
        }
        p.center(
            rect(40., 654., 500., 34.),
            "Up / Down    Choose        Enter    Select",
            15,
            INK,
        );
    }

    fn films(&self, p: &mut Page) {
        let words = &dungeon_core::hints::words().prologue;
        let (dx, dy) = films_moved();
        p.center(rect(104. + dx, 328. + dy, 370., 42.), "Prologue", 32, GOLD);
        p.rule(158. + dx, 376. + dy, 264.);
        for (i, film) in FILMS.iter().enumerate() {
            let (title, note) = match film {
                Film::Chronicle => (&words.chronicle, &words.chronicle_note),
                Film::Audience => (&words.audience, &words.audience_note),
            };
            let row = self.row(i);
            let y = row.position.y;
            let hot = self.selected == i;
            if hot {
                p.c.draw_rect(row, SELECTED);
                p.c.draw_texture_rect(&*self.pointer, rect(113. + dx, y + 13., 46., 14.), false);
            }
            p.fit_center(
                rect(160. + dx, y + 1., 258., 36.),
                &dungeon_core::text::fill(title),
                25,
                if hot { GOLD } else { INK },
            );
            p.center(
                rect(104. + dx, y + 35., 370., 24.),
                note,
                15,
                if hot { LIGHT } else { FAINT },
            );
        }
        p.rule(158. + dx, 543. + dy, 264.);
        let back = self.row(FILMS.len());
        let hot = self.selected == FILMS.len();
        if hot {
            p.c.draw_rect(back, SELECTED);
        }
        p.center(back, &words.back, 26, if hot { GOLD } else { INK });
        p.center(
            rect(40. + dx, 654. + dy, 500., 34.),
            &words.controls,
            15,
            INK,
        );
    }

    fn fallen(&self, p: &mut Page) {
        p.window(PAGE);
        p.center(rect(0., 34., 1280., 60.), "The fallen", 42, GOLD);
        p.rule(270., 110., 740.);
        if self.bones.is_empty() {
            p.center(
                rect(0., 325., 1280., 50.),
                "No names yet on the stone.",
                24,
                INK,
            );
        }
        for (i, b) in self.bones.iter().rev().take(12).enumerate() {
            let x = 89. + (i % 2) as f32 * 570.;
            let y = 155. + (i / 2) as f32 * 80.;
            p.jewel(Vector2::new(x - 15., y - 6.), 5., GOLD);
            p.text(x, y, &b.name, 18, LIGHT);
            p.text(
                x,
                y + 21.,
                &format!(
                    "{}   ·   {} carried",
                    dungeon_core::road::clock(b.turn),
                    b.carried.len()
                ),
                14,
                FAINT,
            );
            p.paragraph(rect(x, y + 41., 522., 36.), &b.cause, 14, INK);
        }
        p.center(
            rect(0., 638., 1280., 42.),
            "Esc or click to return",
            18,
            GOLD,
        );
    }
}
