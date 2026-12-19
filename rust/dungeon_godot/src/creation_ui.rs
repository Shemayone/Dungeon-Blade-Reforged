//! Character creation: pick a background or spend the points by hand,
//! watch the derived values follow, name the looter and begin.

use dungeon_core::background::common_kit;
use dungeon_core::rng::Rng;
use dungeon_core::rules::{CREATION_MAX_RATING, CREATION_POINTS, MIN_RATING};
use dungeon_core::{names, Attribute, Background, Character, ItemKind, Skill};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
    LineEdit,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::game::Game;

const LIST_X: f32 = 32.0;
const LIST_Y: f32 = 104.0;
const LIST_W: f32 = 236.0;
const ROW_H: f32 = 32.0;
const SHEET_X: f32 = 300.0;
const SHEET_Y: f32 = 104.0;
const BLOCK_W: f32 = 286.0;
const BLOCK_H: f32 = 164.0;
const LINE_H: f32 = 30.0;
const SIDE_X: f32 = 880.0;
const SIDE_W: f32 = 368.0;
const BUTTON: f32 = 22.0;

const INK: Color = Color::from_rgba(0.89, 0.86, 0.8, 1.0);
const FAINT: Color = Color::from_rgba(0.62, 0.58, 0.52, 1.0);
const GOLD: Color = Color::from_rgba(0.81, 0.67, 0.35, 1.0);
const PANEL: Color = Color::from_rgba(0.16, 0.12, 0.12, 1.0);
const RAISED: Color = Color::from_rgba(0.26, 0.19, 0.18, 1.0);
const DULL: Color = Color::from_rgba(0.2, 0.17, 0.17, 1.0);

/// Something on the screen that can be clicked or pointed at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Background(Option<Background>),
    Attribute(Attribute, i8),
    Skill(Skill, i8),
    /// The name of a skill, for its description.
    SkillName(Skill),
    NewName,
    Begin,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct CreationUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    character: Character,
    background: Option<Background>,
    name_edit: Option<Gd<LineEdit>>,
    rng: Rng,
    hover: Option<Hit>,
    /// Begin was asked for with points still to spend: the next asks no more.
    warned: bool,
    art: crate::art::Art,
}

#[godot_api]
impl IControl for CreationUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            character: Background::ALL[0].character(),
            background: Some(Background::ALL[0]),
            name_edit: None,
            rng: Rng::new(1),
            hover: None,
            warned: false,
            art: crate::art::Art::default(),
        }
    }

    fn ready(&mut self) {
        self.art = crate::art::Art::load();
        let mut edit = LineEdit::new_alloc();
        edit.set_position(Vector2::new(SIDE_X, 112.0));
        edit.set_size(Vector2::new(SIDE_W - 110.0, 34.0));
        edit.set_max_length(28);
        self.base_mut().add_child(&edit);
        self.name_edit = Some(edit);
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
        text(&mut c, Vector2::new(LIST_X, 50.0), "A new looter", 30, GOLD);
        text(
            &mut c,
            Vector2::new(LIST_X, 78.0),
            "Choose a background, or spend the points yourself. Nothing is locked: any looter may learn any skill later.",
            15,
            FAINT,
        );

        let hits = self.layout();
        let hover = self.hover;
        let button = |c: &mut Gd<CanvasItem>, rect: Rect2, label: &str, live: bool, hot: bool| {
            c.draw_rect(
                rect,
                if hot && live {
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
            let col = if hot && live {
                PANEL
            } else if live {
                INK
            } else {
                FAINT
            };
            let w = label.len() as f32 * 8.0;
            text(
                c,
                rect.position + Vector2::new((rect.size.x - w) / 2.0, rect.size.y / 2.0 + 6.0),
                label,
                16,
                col,
            );
        };

        // Backgrounds.
        text(
            &mut c,
            Vector2::new(LIST_X, LIST_Y - 8.0),
            "Background",
            14,
            FAINT,
        );
        for (rect, hit) in &hits {
            let Hit::Background(b) = hit else { continue };
            let chosen = *b == self.background;
            let hot = hover == Some(*hit);
            c.draw_rect(
                *rect,
                if chosen {
                    GOLD
                } else if hot {
                    RAISED
                } else {
                    PANEL
                },
            );
            let label = b.map_or("Blank slate", |b| b.name());
            text(
                &mut c,
                rect.position + Vector2::new(12.0, 22.0),
                label,
                17,
                if chosen { PANEL } else { INK },
            );
        }
        let mut y = LIST_Y + 9.0 * (ROW_H + 2.0) + 24.0;
        let blurb = match self.background {
            Some(b) => b.description(),
            None => "No trade, no past worth telling. Every point is yours to place, and you leave camp with only the common kit.",
        };
        for line in wrap(blurb, 30) {
            text(&mut c, Vector2::new(LIST_X, y), &line, 14, INK);
            y += 19.0;
        }
        if let Some(b) = self.background {
            y += 8.0;
            text(&mut c, Vector2::new(LIST_X, y), "Known for", 13, FAINT);
            for s in b.strong_skills() {
                y += 19.0;
                text(&mut c, Vector2::new(LIST_X + 10.0, y), s.name(), 14, GOLD);
            }
        }

        // Ratings.
        for (i, a) in Attribute::ALL.into_iter().enumerate() {
            let origin = block_origin(i);
            c.draw_rect(
                Rect2::new(origin, Vector2::new(BLOCK_W - 12.0, BLOCK_H - 12.0)),
                PANEL,
            );
            let rating = self.character.attribute(a);
            text(
                &mut c,
                origin + Vector2::new(10.0, 26.0),
                a.name(),
                19,
                GOLD,
            );
            pips(&mut c, origin + Vector2::new(134.0, 14.0), rating, GOLD);
            for (n, s) in a.skills().into_iter().enumerate() {
                let at = origin + Vector2::new(10.0, 44.0 + (n as f32 + 1.0) * LINE_H - 8.0);
                let hot = hover == Some(Hit::SkillName(s));
                text(&mut c, at, s.name(), 16, if hot { GOLD } else { INK });
                pips(
                    &mut c,
                    Vector2::new(origin.x + 134.0, at.y - 12.0),
                    self.character.skill(s),
                    INK,
                );
            }
        }
        for (rect, hit) in &hits {
            let (label, live) = match hit {
                Hit::Attribute(a, d) => (*d, self.can_change_attribute(*a, *d)),
                Hit::Skill(s, d) => (*d, self.can_change_skill(*s, *d)),
                _ => continue,
            };
            button(
                &mut c,
                *rect,
                if label > 0 { "+" } else { "-" },
                live,
                hover == Some(*hit),
            );
        }

        // Name, points, derived values, kit.
        // The face of the chosen background, beside the points.
        if let Some(b) = self.background {
            let frame = Rect2::new(
                Vector2::new(SIDE_X + SIDE_W - 84.0, 160.0),
                Vector2::splat(84.0),
            );
            let face = Rect2::new(frame.position + Vector2::splat(2.0), Vector2::splat(80.0));
            if self
                .art
                .portrait(&mut c, &crate::art::background_slug(b), face)
            {
                c.draw_rect_ex(frame, GOLD).filled(false).width(1.0).done();
            }
        }
        text(&mut c, Vector2::new(SIDE_X, 100.0), "Name", 14, FAINT);
        let left = CREATION_POINTS - self.character.points_spent();
        text(
            &mut c,
            Vector2::new(SIDE_X, 190.0),
            "Points left",
            14,
            FAINT,
        );
        text(
            &mut c,
            Vector2::new(SIDE_X, 226.0),
            &format!("{left} of {CREATION_POINTS}"),
            30,
            if left == 0 { INK } else { GOLD },
        );
        let ch = &self.character;
        let derived = [
            ("Stamina pool", ch.stamina_pool(), "blows, digging, running"),
            (
                "Carry limit",
                ch.carry_limit(),
                "stones before it slows you",
            ),
            (
                "Wound threshold",
                ch.wound_threshold(),
                "damage for a serious wound",
            ),
            ("Initiative", ch.initiative(), "who acts first in a fight"),
            ("Nerve", ch.nerve(), "dread held before panic"),
        ];
        let mut y = 268.0;
        for (name, value, note) in derived {
            text(&mut c, Vector2::new(SIDE_X, y), name, 16, INK);
            text(
                &mut c,
                Vector2::new(SIDE_X + 140.0, y),
                &value.to_string(),
                16,
                GOLD,
            );
            text(&mut c, Vector2::new(SIDE_X + 176.0, y), note, 13, FAINT);
            y += 24.0;
        }
        y += 14.0;
        text(&mut c, Vector2::new(SIDE_X, y), "Starting kit", 14, FAINT);
        for line in wrap(&self.kit_text(), 46) {
            y += 20.0;
            text(&mut c, Vector2::new(SIDE_X, y), &line, 14, INK);
        }
        // The same stuck door for everyone, so the odds can be compared.
        y += 34.0;
        text(
            &mut c,
            Vector2::new(SIDE_X, y),
            "Forcing a stuck door (Might, Standard 10)",
            14,
            FAINT,
        );
        y += 22.0;
        text(
            &mut c,
            Vector2::new(SIDE_X, y),
            &format!("{}% a try", self.door_odds()),
            18,
            GOLD,
        );

        if self.warned && left > 0 {
            let points = if left == 1 { "point is" } else { "points are" };
            for (n, line) in [
                format!("{left} {points} not spent, and will be lost"),
                "once you set out. Begin again to go anyway.".to_string(),
            ]
            .iter()
            .enumerate()
            {
                text(
                    &mut c,
                    Vector2::new(SIDE_X, 606.0 + 18.0 * n as f32),
                    line,
                    14,
                    GOLD,
                );
            }
        }

        for (rect, hit) in &hits {
            match hit {
                Hit::NewName => button(&mut c, *rect, "Another", true, hover == Some(*hit)),
                Hit::Begin => button(&mut c, *rect, "Begin  (Enter)", true, hover == Some(*hit)),
                _ => {}
            }
        }

        // What the pointed-at skill is for.
        if let Some(Hit::SkillName(s) | Hit::Skill(s, _)) = hover {
            let cost = self
                .character
                .skill_raise_cost(s)
                .map_or(String::new(), |c| format!("  Next step: {c} points."));
            text(
                &mut c,
                Vector2::new(SHEET_X, SHEET_Y + 3.0 * BLOCK_H + 22.0),
                &format!("{}: {}{cost}", s.name(), s.purpose()),
                14,
                INK,
            );
        } else if let Some(Hit::Attribute(a, _)) = hover {
            let cost = self
                .character
                .attribute_raise_cost(a)
                .map_or(String::new(), |c| format!("Next step: {c} points. "));
            text(
                &mut c,
                Vector2::new(SHEET_X, SHEET_Y + 3.0 * BLOCK_H + 22.0),
                &format!("{}. {cost}Lowering it to 1 gives 2 points back.", a.name()),
                14,
                INK,
            );
        } else {
            text(
                &mut c,
                Vector2::new(SHEET_X, SHEET_Y + 3.0 * BLOCK_H + 22.0),
                "Up and Down choose a background. Point at a skill to see what it is for.",
                14,
                FAINT,
            );
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            let hit = self.hit_at(motion.get_position());
            if hit != self.hover {
                self.hover = hit;
                self.base_mut().queue_redraw();
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if button.is_pressed() && button.get_button_index() == MouseButton::LEFT {
                if let Some(hit) = self.hit_at(button.get_position()) {
                    self.activate(hit);
                }
            }
        }
    }
}

#[godot_api]
impl CreationUi {
    /// Begin, called deferred from the game's key handler.
    #[func]
    fn begin_now(&mut self) {
        self.begin();
    }
}

impl CreationUi {
    /// Seeds the name generator and proposes a first name.
    pub(crate) fn start(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
        self.new_name();
    }

    fn new_name(&mut self) {
        let name = names::looter_name(&mut self.rng);
        if let Some(edit) = &mut self.name_edit {
            edit.set_text(&name);
        }
    }

    fn hit_at(&self, at: Vector2) -> Option<Hit> {
        self.layout()
            .into_iter()
            .find(|(rect, _)| rect.contains_point(at))
            .map(|(_, hit)| hit)
    }

    /// Every clickable rectangle on the screen.
    fn layout(&self) -> Vec<(Rect2, Hit)> {
        let mut out = Vec::new();
        let choices = Background::ALL.into_iter().map(Some).chain([None]);
        for (i, b) in choices.enumerate() {
            out.push((
                Rect2::new(
                    Vector2::new(LIST_X, LIST_Y + i as f32 * (ROW_H + 2.0)),
                    Vector2::new(LIST_W, ROW_H),
                ),
                Hit::Background(b),
            ));
        }
        for (i, a) in Attribute::ALL.into_iter().enumerate() {
            let origin = block_origin(i);
            let buttons = |y: f32| {
                let x = origin.x + BLOCK_W - 12.0 - 2.0 * (BUTTON + 6.0);
                [
                    Rect2::new(Vector2::new(x, y), Vector2::splat(BUTTON)),
                    Rect2::new(Vector2::new(x + BUTTON + 6.0, y), Vector2::splat(BUTTON)),
                ]
            };
            let [minus, plus] = buttons(origin.y + 9.0);
            out.push((minus, Hit::Attribute(a, -1)));
            out.push((plus, Hit::Attribute(a, 1)));
            for (n, s) in a.skills().into_iter().enumerate() {
                let y = origin.y + 44.0 + n as f32 * LINE_H;
                let [minus, plus] = buttons(y + 2.0);
                out.push((minus, Hit::Skill(s, -1)));
                out.push((plus, Hit::Skill(s, 1)));
                out.push((
                    Rect2::new(Vector2::new(origin.x, y), Vector2::new(180.0, LINE_H)),
                    Hit::SkillName(s),
                ));
            }
        }
        out.push((
            Rect2::new(
                Vector2::new(SIDE_X + SIDE_W - 100.0, 112.0),
                Vector2::new(100.0, 34.0),
            ),
            Hit::NewName,
        ));
        out.push((
            Rect2::new(Vector2::new(SIDE_X, 644.0), Vector2::new(SIDE_W, 48.0)),
            Hit::Begin,
        ));
        out
    }

    fn can_change_attribute(&self, a: Attribute, delta: i8) -> bool {
        let next = self.character.attribute(a) as i8 + delta;
        let mut trial = self.character.clone();
        (MIN_RATING as i8..=CREATION_MAX_RATING as i8).contains(&next)
            && trial.set_attribute(a, next as u8, CREATION_POINTS)
    }

    fn can_change_skill(&self, s: Skill, delta: i8) -> bool {
        let next = self.character.skill(s) as i8 + delta;
        let mut trial = self.character.clone();
        (MIN_RATING as i8..=CREATION_MAX_RATING as i8).contains(&next)
            && trial.set_skill(s, next as u8, CREATION_POINTS)
    }

    fn activate(&mut self, hit: Hit) {
        if hit != Hit::Begin {
            self.warned = false;
        }
        match hit {
            Hit::Background(b) => self.choose(b),
            Hit::Attribute(a, d) => {
                if self.can_change_attribute(a, d) {
                    let next = (self.character.attribute(a) as i8 + d) as u8;
                    self.character.set_attribute(a, next, CREATION_POINTS);
                }
            }
            Hit::Skill(s, d) => {
                if self.can_change_skill(s, d) {
                    let next = (self.character.skill(s) as i8 + d) as u8;
                    self.character.set_skill(s, next, CREATION_POINTS);
                }
            }
            Hit::SkillName(_) => {}
            Hit::NewName => self.new_name(),
            Hit::Begin => self.begin(),
        }
        self.base_mut().queue_redraw();
    }

    fn choose(&mut self, background: Option<Background>) {
        self.warned = false;
        self.background = background;
        self.character = background.map_or_else(Character::default, |b| b.character());
        self.base_mut().queue_redraw();
    }

    /// Moves the choice up or down the list of backgrounds.
    pub(crate) fn cycle(&mut self, step: i32) {
        let choices: Vec<Option<Background>> = Background::ALL
            .into_iter()
            .map(Some)
            .chain([None])
            .collect();
        let at = choices
            .iter()
            .position(|b| *b == self.background)
            .unwrap_or(0) as i32;
        let next = (at + step).rem_euclid(choices.len() as i32) as usize;
        self.choose(choices[next]);
    }

    pub(crate) fn begin(&mut self) {
        // Points left on the table are gone for good: say so once.
        if !self.warned && self.character.points_spent() < CREATION_POINTS {
            self.warned = true;
            self.base_mut().queue_redraw();
            return;
        }
        let name = self
            .name_edit
            .as_ref()
            .map(|e| e.get_text().to_string())
            .unwrap_or_default();
        let name = name.trim();
        let name = if name.is_empty() { "Nameless" } else { name }.to_string();
        let (character, background) = (self.character.clone(), self.background);
        if let Some(mut game) = self.game.clone() {
            self.base_mut().set_visible(false);
            game.bind_mut().begin(&name, character, background);
        }
    }

    fn kit_text(&self) -> String {
        let own = self.background.map(|b| b.kit()).unwrap_or_default();
        // Common gear in a slot the background fills is left at camp.
        let slots: Vec<_> = own.iter().map(|(_, place)| *place).collect();
        let common = common_kit().iter().filter(|(_, place)| {
            matches!(place, dungeon_core::KitPlace::Pack) || !slots.contains(place)
        });
        let mut counts: Vec<(ItemKind, u32)> = Vec::new();
        for (kind, _) in own.iter().chain(common) {
            match counts.iter_mut().find(|(k, _)| k == kind) {
                Some((_, n)) => *n += 1,
                None => counts.push((*kind, 1)),
            }
        }
        counts
            .iter()
            .map(|(kind, n)| {
                if *n > 1 {
                    format!("{n} x {}", kind.name())
                } else {
                    kind.name().to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Chance of forcing a stuck door with this character and kit.
    fn door_odds(&self) -> u32 {
        use dungeon_core::check::{chance, Difficulty, Modifier, SUPPORT_RATING};
        let crowbar = self
            .background
            .is_some_and(|b| b.kit().iter().any(|(k, _)| *k == ItemKind::Crowbar));
        let modifiers = if crowbar || self.character.skill(Skill::Might) >= SUPPORT_RATING {
            Vec::new()
        } else {
            vec![Modifier::new("bare hands", -4)]
        };
        chance(
            &self.character,
            Skill::Might,
            Difficulty::Standard,
            &modifiers,
        )
    }
}

fn block_origin(i: usize) -> Vector2 {
    Vector2::new(
        SHEET_X + (i % 2) as f32 * BLOCK_W,
        SHEET_Y + (i / 2) as f32 * BLOCK_H,
    )
}

/// Six small squares, `rating` of them filled.
fn pips(c: &mut Gd<CanvasItem>, at: Vector2, rating: u8, col: Color) {
    for n in 0..6u8 {
        let rect = Rect2::new(
            at + Vector2::new(n as f32 * 13.0, 0.0),
            Vector2::splat(10.0),
        );
        if n < rating {
            c.draw_rect(rect, col);
        } else {
            c.draw_rect_ex(rect, FAINT).filled(false).width(1.0).done();
        }
    }
}

/// Breaks text into lines of at most `width` characters at spaces.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
