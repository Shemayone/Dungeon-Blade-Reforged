//! The title, the names of the fallen and the walk to the barrows.
use dungeon_core::save::{Bones, Header};
use godot::classes::{
    Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion, Texture2D,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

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

const STORY: [&str; 3] = [
    "They buried their kings with gold beneath their tongues.",
    "Last winter, the frost split a stone on the moor.",
    "By spring, the dead were asking for their gold.",
];
const BEAT: f32 = 4.0;
const SCENE_FRAMES: f32 = 4.0;

enum Screen {
    Title,
    Prologue(f32),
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
    selected: Entry,
    screen: Screen,
    scene_time: f32,
    vault: OnReady<Gd<Texture2D>>,
    moor: OnReady<Gd<Texture2D>>,
    logo: OnReady<Gd<Texture2D>>,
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
            selected: Entry::NewLooter,
            screen: Screen::Title,
            scene_time: 0.0,
            vault: OnReady::from_loaded("res://front/vault.webp"),
            moor: OnReady::from_loaded("res://front/moor.webp"),
            logo: OnReady::from_loaded("res://front/title.webp"),
            pointer: OnReady::from_loaded("res://art/ui/pointer.png"),
        }
    }

    fn process(&mut self, delta: f64) {
        if !self.base().is_visible_in_tree() || matches!(self.screen, Screen::Fallen) {
            return;
        }
        let frame_time = if matches!(self.screen, Screen::Title) {
            0.28
        } else {
            0.15
        };
        let old_frame = self.scene_time.floor();
        self.scene_time = (self.scene_time + delta as f32 / frame_time) % SCENE_FRAMES;
        if let Screen::Prologue(t) = &mut self.screen {
            *t += delta as f32;
            if *t >= BEAT * STORY.len() as f32 {
                self.screen = Screen::Title;
            }
            self.base_mut().queue_redraw();
        } else if old_frame != self.scene_time.floor() {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let mut p = Page::new(self.to_gd().upcast());
        if matches!(self.screen, Screen::Trail(..) | Screen::Prologue(_)) {
            self.scene(&mut p, &self.moor, rect(0., 0., 1280., 496.));
            p.window(rect(16., 496., 1248., 208.));
        }
        match &self.screen {
            Screen::Title => self.title(&mut p),
            Screen::Fallen => self.fallen(&mut p),
            Screen::Prologue(t) => {
                let beat = t / BEAT;
                let opacity = (beat.fract().min(1.0 - beat.fract()) * 6.0).min(1.0);
                let mut color = LIGHT;
                color.a = opacity;
                p.center(rect(40., 537., 1200., 52.), STORY[beat as usize], 30, color);
                p.c.draw_rect(rect(435., 615., 410., 1.), LINE);
                for i in 0..STORY.len() {
                    let at = Vector2::new(614. + 26. * i as f32, 615.);
                    p.jewel(at, 6., if i == beat as usize { LIGHT } else { LINE });
                }
                p.center(
                    rect(0., 653., 1280., 32.),
                    "Enter or click to skip",
                    15,
                    FAINT,
                );
            }
            Screen::Trail(name, stage) => {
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
                } else {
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
        if !self.base().is_visible() || !matches!(self.screen, Screen::Title) {
            return;
        }
        match self.selected {
            Entry::Fallen => self.screen = Screen::Fallen,
            Entry::Prologue => self.screen = Screen::Prologue(0.0),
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
        self.selected = self.entries()[0].0;
        self.base_mut().queue_redraw();
    }

    pub(crate) fn intro(&mut self) {
        if self.saved.is_none() && self.bones.is_empty() && self.trouble.is_empty() {
            self.screen = Screen::Prologue(0.0);
        }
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
        if matches!(self.screen, Screen::Fallen | Screen::Prologue(_)) {
            self.screen = Screen::Title;
            self.base_mut().queue_redraw();
        }
    }

    fn entries(&self) -> &'static [(Entry, &'static str)] {
        if self.saved.as_ref().is_some_and(|h| h.dead_of.is_none()) {
            &ENTRIES
        } else {
            &ENTRIES[1..]
        }
    }

    fn row(&self, i: usize) -> Rect2 {
        let top = if self.entries().len() == ENTRIES.len() {
            322.
        } else {
            340.
        };
        rect(112., top + i as f32 * 44., 354., 40.)
    }

    fn entry_at(&self, at: Vector2) -> Option<Entry> {
        if !matches!(self.screen, Screen::Title) {
            return None;
        }
        self.entries()
            .iter()
            .enumerate()
            .find(|(i, _)| self.row(*i).contains_point(at))
            .map(|(_, (e, _))| *e)
    }

    pub(crate) fn key(&mut self, key: Key, echo: bool) {
        if !matches!(self.screen, Screen::Title) {
            if !echo && matches!(key, Key::ESCAPE | Key::ENTER | Key::KP_ENTER | Key::SPACE) {
                self.dismiss();
            }
            return;
        }
        let entries = self.entries();
        let step = match key {
            Key::UP | Key::KP_8 => entries.len() - 1,
            Key::DOWN | Key::KP_2 => 1,
            Key::ENTER | Key::KP_ENTER if !echo => {
                self.base_mut().call_deferred("choose_now", &[]);
                return;
            }
            _ => return,
        };
        let current = entries
            .iter()
            .position(|(e, _)| *e == self.selected)
            .unwrap_or(0);
        self.selected = entries[(current + step) % entries.len()].0;
        self.base_mut().queue_redraw();
    }

    // Both scene strips use four frames at 4x on the 1280x720 page.
    fn scene(&self, p: &mut Page, strip: &Gd<Texture2D>, dest: Rect2) {
        let width = strip.get_width() as f32 / SCENE_FRAMES;
        let src = rect(
            self.scene_time.floor() * width,
            0.,
            width,
            strip.get_height() as f32,
        );
        p.c.draw_texture_rect_region(strip, dest, src);
    }

    fn title(&self, p: &mut Page) {
        p.window(PAGE);
        self.scene(p, &self.vault, rect(572., 12., 696., 696.));
        p.c.draw_texture_rect(&*self.logo, rect(42., 74., 498., 192.), false);
        p.center(
            rect(42., 268., 498., 28.),
            &format!("Version {}", crate::version()),
            15,
            FAINT,
        );
        p.window(rect(76., 308., 428., 342.));
        for (i, &(entry, label)) in self.entries().iter().enumerate() {
            let row = self.row(i);
            let hot = entry == self.selected;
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
                    "Day {}   ·   Turn {}   ·   {} carried",
                    b.day,
                    b.turn,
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
