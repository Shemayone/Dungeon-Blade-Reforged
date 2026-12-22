//! Character creation: pick a background or spend the points by hand,
//! watch the derived values follow, name the looter and begin.

use dungeon_core::background::common_kit;
use dungeon_core::rng::Rng;
use dungeon_core::rules::{CREATION_MAX_RATING, CREATION_POINTS, MIN_RATING};
use dungeon_core::{names, Attribute, Background, Character, ItemKind, Skill};
use godot::classes::{
    Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion, LineEdit,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::front::*;
use crate::game::Game;

const BACK: Rect2 = rect(32., 640., 150., 48.);
const QUICK: Rect2 = rect(192., 640., 170., 48.);
const BEGIN: Rect2 = rect(942., 637., 306., 54.);
const RESET: Rect2 = rect(1158., 21., 90., 36.);
const REROLL: Rect2 = rect(1160., 117., 88., 38.);
const FORGIVING: Rect2 = rect(640., 21., 262., 36.);

/// Something on the screen that can be clicked or pointed at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Background(Option<Background>),
    Attribute(Attribute, i8),
    Skill(Skill, i8),
    /// The name of a skill, for its description.
    SkillName(Skill),
    Derived(usize),
    NewName,
    Back,
    Reset,
    Begin,
    /// Whether the new world forgives a looter who goes down.
    Forgiving,
    /// A background at random, a name, and off.
    Quick,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct CreationUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    character: Character,
    background: Option<Background>,
    name_edit: Option<Gd<LineEdit>>,
    preview: Option<Gd<godot::classes::Sprite2D>>,
    elapsed: f64,
    rng: Rng,
    hover: Option<Hit>,
    replaces: bool,
    /// What there is to spend: more for those who come after.
    budget: i32,
    /// The looter this one follows, if they follow one.
    after: Option<String>,
    /// Confirm before losing points or replacing a living looter.
    warned: bool,
    /// The world about to be made forgives (decision 9.5).
    forgiving: bool,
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
            preview: None,
            elapsed: 0.,
            rng: Rng::new(1),
            hover: None,
            warned: false,
            forgiving: false,
            replaces: false,
            budget: CREATION_POINTS,
            after: None,
            art: crate::art::Art::default(),
        }
    }

    fn ready(&mut self) {
        self.art = crate::art::Art::load();
        // Keep the 2x field preview on whole pixels.
        let mut preview = godot::classes::Sprite2D::new_alloc();
        preview.set_position(Vector2::new(1190., 248.));
        preview.set_scale(Vector2::splat(2.));
        preview.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        preview.set_hframes(6);
        self.base_mut().add_child(&preview);
        self.preview = Some(preview);

        let mut edit = LineEdit::new_alloc();
        edit.set_position(Vector2::new(942., 117.));
        edit.set_size(Vector2::new(210., 38.));
        edit.set_placeholder("Nameless");
        edit.set_max_length(28);
        edit.set_select_all_on_focus(true);
        edit.add_theme_color_override("font_color", LIGHT);
        edit.add_theme_color_override("caret_color", GOLD);
        for (state, col) in [("normal", LINE), ("focus", GOLD)] {
            let mut style = godot::classes::StyleBoxFlat::new_gd();
            style.set_bg_color(PANEL);
            style.set_border_color(col);
            style.set_border_width_all(1);
            style.set_content_margin_all(7.);
            edit.add_theme_stylebox_override(state, &style);
        }
        self.base_mut().add_child(&edit);
        self.name_edit = Some(edit);
    }

    fn process(&mut self, delta: f64) {
        if self.base().is_visible() {
            self.elapsed = (self.elapsed + delta) % 1.;
            if let Some(preview) = &mut self.preview {
                preview.set_frame((self.elapsed * 6.) as i32);
            }
        }
    }

    fn draw(&mut self) {
        let mut p = Page::new(self.to_gd().upcast());
        p.window(PAGE);
        p.heading(
            32.,
            51.,
            if self.after.is_some() {
                "The next looter"
            } else {
                "A new looter"
            },
            34,
        );
        if self.after.is_none() {
            // A new world: whether it forgives is chosen now, for good.
            p.rule(305., 40., 320.);
            let label = if self.forgiving {
                "Forgiving world: on"
            } else {
                "Forgiving world: off"
            };
            p.button(FORGIVING, label, 15, self.hover == Some(Hit::Forgiving));
        } else {
            p.rule(305., 40., 595.);
        }
        let left = self.budget - self.character.points_spent();
        p.center(
            rect(925., 19., 230., 42.),
            &format!("{left} points left"),
            21,
            LIGHT,
        );
        p.heading(32., 99., "Background", 21);
        p.heading(366., 99., "Attributes & skills", 21);
        p.heading(942., 99., "Name", 21);
        p.text(
            613.,
            98.,
            &match &self.after {
                Some(dead) => format!(
                    "{} points. You follow {}.",
                    self.budget,
                    dead.split(' ').next().unwrap_or(dead)
                ),
                None => format!("{} points. Lower a rating to refund points.", self.budget),
            },
            14,
            FAINT,
        );
        self.backgrounds(&mut p);
        self.ratings(&mut p);
        self.summary(&mut p);

        p.rule(32., 612., 1216.);
        p.button(BACK, "Back  [Esc]", 17, self.hover == Some(Hit::Back));
        p.button(QUICK, "Quick start", 17, self.hover == Some(Hit::Quick));
        p.button(RESET, "Reset", 15, self.hover == Some(Hit::Reset));
        p.button(REROLL, "Reroll", 15, self.hover == Some(Hit::NewName));
        let label = if self.warned {
            "Confirm  [Enter]"
        } else {
            "Begin  [Enter]"
        };
        p.button(BEGIN, label, 22, true);
        if self.hover == Some(Hit::Begin) {
            p.outline(BEGIN.grow(-4.), GOLD);
        }
        self.hint(&p, left);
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
    pub(crate) fn start(&mut self, seed: u64, replaces: bool) {
        self.hover = None;
        self.replaces = replaces;
        self.budget = CREATION_POINTS;
        self.after = None;
        self.forgiving = false;
        self.choose(Some(Background::Thief));
        self.rng = Rng::new(seed);
        self.new_name();
    }

    /// The looter follows one who died in this camp's fields, and may
    /// have more to spend than they had.
    pub(crate) fn follow(&mut self, dead: &str, budget: i32) {
        self.after = Some(dead.to_string());
        self.budget = budget;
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

    fn backgrounds(&self, p: &mut Page) {
        for (i, b) in choices().enumerate() {
            let area = portrait_rect(i);
            let chosen = self.background == b;
            let hot = self.hover == Some(Hit::Background(b));
            let slug = b.map_or_else(|| "wanderer".into(), crate::art::background_slug);
            self.art.portrait(
                &mut p.c,
                &slug,
                rect(area.position.x + 9., area.position.y, 78., 78.),
            );
            if !chosen && !hot {
                p.c.draw_rect(area, Color::from_rgba(0., 0., 0., 0.24));
            }
            let caption = rect(area.position.x, area.position.y + 60., 96., 22.);
            p.c.draw_rect(caption, if chosen { SELECTED } else { PANEL });
            p.c.draw_string_ex(
                &p.body,
                caption.position + Vector2::new(0., 16.),
                b.map_or("Blank slate", |b| b.name()),
            )
            .alignment(godot::global::HorizontalAlignment::CENTER)
            .width(96.)
            .font_size(if b == Some(Background::Necromancer) {
                13
            } else {
                16
            })
            .modulate(if chosen { LIGHT } else { INK })
            .done();
            p.outline(area, if chosen || hot { GOLD } else { LINE });
            if chosen {
                p.outline(area.grow(3.), GOLD);
                p.jewel(Vector2::new(area.center().x, area.position.y), 6., GOLD);
            }
        }
        let (name, description) = self.background.map_or(
            ("Blank slate", "No trade, no past worth telling. Every point is yours to place. You set out with only the common kit."),
            |b| (b.name(), b.description()));
        p.heading(32., 496., name, 23);
        p.paragraph(rect(32., 518., 310., 64.), description, 15, INK);
        if let Some(b) = self.background {
            let strengths = b.strong_skills().map(|s| s.name()).join("  ·  ");
            p.text(32., 591., &strengths, 14, GOLD);
        }
    }

    fn ratings(&self, p: &mut Page) {
        for (i, a) in Attribute::ALL.into_iter().enumerate() {
            let at = block_origin(i);
            let block = Rect2::new(at, Vector2::new(270., 151.));
            p.c.draw_rect(block, PANEL);
            p.c.draw_rect(rect(at.x, at.y, 270., 43.), RAISED);
            p.outline(block, LINE);
            let rows = std::iter::once((a.name(), self.character.attribute(a)))
                .chain(a.skills().map(|s| (s.name(), self.character.skill(s))));
            for (n, (name, rating)) in rows.enumerate() {
                let y = line_center(at, n);
                let col = if n == 0 { GOLD } else { INK };
                if n == 0 {
                    p.heading(at.x + 10., y + 6., name, 17);
                } else {
                    p.text(at.x + 10., y + 5., name, 15, col);
                }
                for j in 0..CREATION_MAX_RATING {
                    let center = Vector2::new(at.x + 173. + j as f32 * 13., y);
                    p.jewel(center, 5., if j < rating { col } else { LINE });
                    if j >= rating {
                        p.jewel(center, 3.5, PANEL);
                    }
                }
            }
        }
        for (area, hit) in self.layout() {
            let (delta, enabled) = match hit {
                Hit::Attribute(a, d) => (d, self.can_change_attribute(a, d)),
                Hit::Skill(s, d) => (d, self.can_change_skill(s, d)),
                _ => continue,
            };
            let hot = self.hover == Some(hit) && enabled;
            let color = if hot {
                LIGHT
            } else if enabled {
                GOLD
            } else {
                LINE
            };
            if hot {
                p.c.draw_rect(area, SELECTED);
            }
            p.outline(area, if hot { GOLD } else { LINE });
            let middle = area.center();
            p.c.draw_rect(rect(middle.x - 5., middle.y - 1., 10., 2.), color);
            if delta > 0 {
                p.c.draw_rect(rect(middle.x - 1., middle.y - 5., 2., 10.), color);
            }
        }
    }

    fn derived(&self) -> [(&'static str, i32, &'static str); 5] {
        let ch = &self.character;
        [
            (
                "Stamina pool",
                ch.stamina_pool(),
                "Stamina pays for blows, digging and running.",
            ),
            (
                "Carry limit",
                ch.carry_limit(),
                "The weight in stones you can carry before it slows you down.",
            ),
            (
                "Wound threshold",
                ch.wound_threshold(),
                "A single blow above this much damage leaves a serious wound.",
            ),
            (
                "Initiative",
                ch.initiative(),
                "Decides who acts first in a fight.",
            ),
            (
                "Nerve",
                ch.nerve(),
                "How much dread you can bear before panic takes hold.",
            ),
        ]
    }

    fn summary(&self, p: &mut Page) {
        let x = 942.;
        p.heading(x, 199., "In the field", 20);
        for (i, (name, value, _)) in self.derived().into_iter().enumerate() {
            let y = 232. + 25. * i as f32;
            let hot = self.hover == Some(Hit::Derived(i));
            p.text(x, y, name, 15, if hot { GOLD } else { INK });
            p.text(x + 154., y, &value.to_string(), 16, GOLD);
        }
        p.rule(x, 354., 306.);
        p.heading(x, 390., "Starting kit", 20);
        let silver = self.background.unwrap_or(Background::Thief).silver();
        p.text(1162., 389., &format!("{silver} silver"), 15, GOLD);
        p.paragraph(rect(x, 419., 306., 90.), &self.kit_text(), 15, INK);
        p.rule(x, 513., 306.);
        p.heading(x, 548., "Force a stuck door", 18);
        p.text(x, 580., "Might  ·  Standard 10", 15, FAINT);
        p.center(
            rect(1163., 546., 85., 44.),
            &format!("{}%", self.door_odds()),
            26,
            LIGHT,
        );
    }

    fn hint(&self, p: &Page, left: i32) {
        if self.warned {
            let mut warning = Vec::new();
            if self.replaces {
                warning.push("This will replace your saved looter.".to_string());
            }
            if left > 0 {
                warning.push(format!("You will lose {left} unspent points."));
            }
            p.text(380., 650., &warning.join(" "), 16, GOLD);
            p.text(380., 677., "Confirm to set out anyway.", 15, INK);
            return;
        }

        let (name, desc, cost, level) = match self.hover {
            Some(Hit::Quick) => {
                p.text(
                    380.,
                    650.,
                    "Quick start  ·  a looter made for you",
                    16,
                    GOLD,
                );
                p.paragraph(
                    rect(380., 669., 540., 36.),
                    "One of the backgrounds at random, as it comes, with a name of its own. You set out at once.",
                    14,
                    INK,
                );
                return;
            }
            Some(Hit::Forgiving) => {
                p.text(
                    380.,
                    650.,
                    "A forgiving world  ·  chosen now, kept for the whole world",
                    16,
                    GOLD,
                );
                p.paragraph(
                    rect(380., 669., 540., 36.),
                    "Go down and you wake in camp at the next dawn with one serious wound and nothing you carried, which lies where you fell. Skills, rites and marks are kept.",
                    14,
                    INK,
                );
                return;
            }
            Some(Hit::Derived(i)) => {
                let (name, value, desc) = self.derived()[i];
                p.text(380., 650., &format!("{name}  ·  {value}"), 16, GOLD);
                p.text(380., 677., desc, 15, INK);
                return;
            }
            Some(Hit::SkillName(s) | Hit::Skill(s, _)) => (
                s.name(),
                {
                    let [first, second] = dungeon_core::perk::Perk::of(s);
                    format!(
                        "{} Perks: {} at 4, {} at 6.",
                        s.purpose(),
                        first.name(),
                        second.name()
                    )
                },
                self.character.skill_raise_cost(s),
                self.character.skill(s),
            ),
            Some(Hit::Attribute(a, _)) => (
                a.name(),
                "Lowering an attribute to 1 refunds 2 points.".to_string(),
                self.character.attribute_raise_cost(a),
                self.character.attribute(a),
            ),
            _ => {
                p.text(
                    380.,
                    650.,
                    "↑  ↓   Choose a background. Hover over a skill to see what it does.",
                    15,
                    INK,
                );
                p.text(
                    380.,
                    677.,
                    "Any looter can learn any skill later.",
                    15,
                    FAINT,
                );
                return;
            }
        };
        let next = if level == CREATION_MAX_RATING {
            "Starting limit reached".into()
        } else {
            format!("Next rank costs {} points", cost.unwrap_or_default())
        };
        p.text(
            380.,
            644.,
            &format!("{name}  ·  {level}  ·  {next}"),
            16,
            GOLD,
        );
        p.paragraph(rect(380., 669., 540., 36.), &desc, 14, INK);
    }

    fn layout(&self) -> Vec<(Rect2, Hit)> {
        let mut out = vec![
            (REROLL, Hit::NewName),
            (BEGIN, Hit::Begin),
            (BACK, Hit::Back),
            (RESET, Hit::Reset),
            (QUICK, Hit::Quick),
        ];
        if self.after.is_none() {
            out.push((FORGIVING, Hit::Forgiving));
        }
        for i in 0..self.derived().len() {
            out.push((
                rect(942., 214. + i as f32 * 25., 185., 25.),
                Hit::Derived(i),
            ));
        }
        for (i, b) in choices().enumerate() {
            out.push((portrait_rect(i), Hit::Background(b)));
        }
        for (i, a) in Attribute::ALL.into_iter().enumerate() {
            let at = block_origin(i);
            let skills = a.skills();
            for n in 0..=skills.len() {
                let y = line_center(at, n);
                for (x, d) in [(132., -1), (236., 1)] {
                    let hit = if n == 0 {
                        Hit::Attribute(a, d)
                    } else {
                        Hit::Skill(skills[n - 1], d)
                    };
                    out.push((rect(at.x + x, y - 13., 26., 26.), hit));
                }
                if n > 0 {
                    out.push((
                        rect(at.x, y - 16., 270., 32.),
                        Hit::SkillName(skills[n - 1]),
                    ));
                }
            }
        }
        out
    }

    fn can_change_attribute(&self, a: Attribute, delta: i8) -> bool {
        let next = self.character.attribute(a) as i8 + delta;
        let mut trial = self.character.clone();
        (MIN_RATING as i8..=CREATION_MAX_RATING as i8).contains(&next)
            && trial.set_attribute(a, next as u8, self.budget)
    }

    fn can_change_skill(&self, s: Skill, delta: i8) -> bool {
        let next = self.character.skill(s) as i8 + delta;
        let mut trial = self.character.clone();
        (MIN_RATING as i8..=CREATION_MAX_RATING as i8).contains(&next)
            && trial.set_skill(s, next as u8, self.budget)
    }

    fn activate(&mut self, hit: Hit) {
        if !matches!(
            hit,
            Hit::Begin | Hit::SkillName(_) | Hit::Derived(_) | Hit::Forgiving
        ) {
            self.warned = false;
        }
        match hit {
            Hit::Background(b) => self.choose(b),
            Hit::Attribute(a, d) => {
                if self.can_change_attribute(a, d) {
                    let next = (self.character.attribute(a) as i8 + d) as u8;
                    self.character.set_attribute(a, next, self.budget);
                }
            }
            Hit::Skill(s, d) => {
                if self.can_change_skill(s, d) {
                    let next = (self.character.skill(s) as i8 + d) as u8;
                    self.character.set_skill(s, next, self.budget);
                }
            }
            Hit::SkillName(_) | Hit::Derived(_) => return,
            Hit::NewName => self.new_name(),
            Hit::Back => {
                if let Some(mut game) = self.game.clone() {
                    game.bind_mut().cancel_creation();
                }
            }
            Hit::Reset => self.choose(self.background),
            Hit::Begin => self.begin(),
            Hit::Forgiving => self.forgiving = !self.forgiving,
            Hit::Quick => self.quick_start(),
        }
        self.base_mut().queue_redraw();
    }

    fn choose(&mut self, background: Option<Background>) {
        self.warned = false;
        self.background = background;
        if let Some(preview) = &mut self.preview {
            let texture = self.art.player_preview(background);
            preview.set_texture(texture.as_ref());
        }
        self.character = background.map_or_else(Character::default, |b| b.character());
        self.base_mut().queue_redraw();
    }

    /// One of the eight backgrounds at random, with a new name, and the
    /// looter sets out (a looter who would replace a living one still
    /// asks first).
    pub(crate) fn quick_start(&mut self) {
        let all = Background::ALL;
        let pick = all[self.rng.below_incl(all.len() as u32 - 1) as usize];
        self.choose(Some(pick));
        self.new_name();
        self.begin();
    }

    /// Turns the forgiving mode of the world about to be made on or off.
    pub(crate) fn toggle_forgiving(&mut self) {
        if self.after.is_none() {
            self.forgiving = !self.forgiving;
            self.base_mut().queue_redraw();
        }
    }

    /// Moves the choice up or down the list of backgrounds.
    pub(crate) fn cycle(&mut self, step: i32) {
        let choices: Vec<_> = choices().collect();
        let at = choices
            .iter()
            .position(|b| *b == self.background)
            .unwrap_or(0) as i32;
        let next = (at + step).rem_euclid(choices.len() as i32) as usize;
        self.choose(choices[next]);
    }

    pub(crate) fn begin(&mut self) {
        if !self.base().is_visible() {
            return;
        }
        if !self.warned && (self.replaces || self.character.points_spent() < self.budget) {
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
            game.bind_mut().forgiving_start = self.after.is_none() && self.forgiving;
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

fn choices() -> impl Iterator<Item = Option<Background>> {
    Background::ALL.into_iter().map(Some).chain([None])
}

fn portrait_rect(i: usize) -> Rect2 {
    rect(
        33. + (i % 3) as f32 * 106.,
        118. + (i / 3) as f32 * 90.,
        96.,
        82.,
    )
}

fn block_origin(i: usize) -> Vector2 {
    Vector2::new(365. + (i % 2) as f32 * 282., 117. + (i / 2) as f32 * 163.)
}

fn line_center(at: Vector2, n: usize) -> f32 {
    at.y + if n == 0 { 22. } else { 28. + n as f32 * 34. }
}
