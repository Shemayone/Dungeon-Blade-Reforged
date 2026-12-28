//! A modal conversation over the map. All choices, numbers and outcomes
//! come from the rules. Mouse and keyboard use the same numbered rows.
use dungeon_core::dialogue::{Dialogue, Next, Portrait};
use dungeon_core::CheckResult;
use godot::classes::{Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::front::{rect, Page, FAINT, GOLD, INK, LIGHT, LINE, PAGE, SELECTED};
use crate::game::Game;

const JADE: Color = Color::from_rgba8(143, 220, 195, 255);
const RED: Color = Color::from_rgba8(242, 138, 108, 255);

#[derive(GodotClass)]
#[class(base=Control)]
pub(crate) struct DialogueUi {
    base: Base<Control>,
    pub game: Option<Gd<Game>>,
    page: Option<Dialogue>,
    roll: Option<CheckResult>,
    selected: usize,
    cart: bool,
}

// At the normal zoom this puts the speakers on either side of centre.
pub const CAMERA_OFFSET: Vector2 = Vector2::new(32., 155.);
const LEFT: f32 = 285.;
const WIDTH: f32 = 945.;
const TOP: f32 = 424.;
const HEIGHT: f32 = 28.;

fn row(n: usize) -> Rect2 {
    rect(LEFT, TOP + n as f32 * HEIGHT, WIDTH, HEIGHT)
}

// Keep the familiar hit targets when possible. A full greeting (eight
// choices plus an introduction) grows upwards instead of covering Esc.
fn reply_lift(page: &Dialogue) -> f32 {
    let spare = if page.detail.is_empty() {
        8
    } else if page
        .replies
        .iter()
        .any(|r| matches!(r.next, Next::Parley(_)))
    {
        // A crew may describe the destination, claim and terms in
        // addition to its mood and the looter's purse.
        3
    } else {
        6
    };
    page.replies.len().saturating_sub(spare) as f32 * HEIGHT
}

fn portrait(p: &mut Page, game: &Game, d: &Dialogue, lift: f32) {
    let area = rect(55., 361. - lift, 192., 192.);
    let mut looter = String::new();
    let face = match d.portrait {
        Portrait::Guide(_) => "portraits/radnar".into(),
        Portrait::Fighter => "portraits/varashi".into(),
        Portrait::Lover => "portraits/vergevil".into(),
        Portrait::Blade => "portraits/speaking_blade".into(),
        Portrait::Elder => "portraits/hollow_elder".into(),
        Portrait::Lighter => "portraits/hollow_boy".into(),
        Portrait::Carver => "portraits/ghoul_king".into(),
        Portrait::Chamberlain => "portraits/chamberlain".into(),
        Portrait::Master => "portraits/odrun".into(),
        Portrait::Wyrm => "portraits/wyrm".into(),
        Portrait::Slab => "portraits/black_slab".into(),
        Portrait::Road(trouble) => format!("portraits/{}", trouble.picture()),
        Portrait::Home(home) => format!("portraits/home_{}", crate::homes::sheet_of(home)),
        Portrait::King => "portraits/taranor".into(),
        Portrait::Maelis => "portraits/maelis".into(),
        Portrait::Ghost(era, _) => format!("portraits/{}", era.sheet()),
        Portrait::VeiledBuyer => "portraits/ysveth_veiled".to_string(),
        Portrait::Sorceress => "portraits/ysveth".to_string(),
        Portrait::Trader(t) => format!("portraits/{}", t.person().id),
        Portrait::Villager(who) => format!("portraits/{}", format!("{who:?}").to_lowercase()),
        Portrait::Looter(bg) => {
            let own = d.name == game.world.player().name;
            looter = if own {
                crate::figure::of_player(&game.world)
            } else {
                crate::figure::named(&game.world, &d.name, bg)
            };
            String::new()
        }
    };
    let frame = area.grow(8.);
    let mid = frame.center();
    p.portrait_ground(frame, 89.);
    if !looter.is_empty() {
        game.art.portrait(&mut p.c, &looter, area);
    } else if let Some(texture) = game.art.sheet(&face) {
        if let Portrait::Ghost(_, stage) = d.portrait {
            let side = texture.get_height() as f32;
            p.c.draw_texture_rect_region(&texture, area, rect(side * stage as f32, 0., side, side));
        } else {
            p.c.draw_texture_rect(&texture, area, false);
        }
    }
    p.outline(frame, GOLD);
    p.outline(frame.grow(-5.), Color::from_rgba8(178, 113, 62, 255));
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            let corner = mid + Vector2::new(x, y) * 102.;
            p.jewel(corner, 8., GOLD);
            p.jewel(corner, 5., SELECTED);
        }
    }
    // Keep an unveiled speaker's whole title beneath the portrait.
    let name = capital(&d.name);
    if let Some((name, title)) = name.split_once(", ") {
        p.center(rect(28., 566. - lift, 246., 38.), name, 24, GOLD);
        p.center(rect(28., 601. - lift, 246., 22.), title, 16, GOLD);
    } else {
        p.fit_center(rect(28., 580. - lift, 246., 42.), &name, 24, GOLD);
    }
    p.fit_center(
        rect(28., 623. - lift, 246., 23.),
        &capital(&d.place),
        16,
        FAINT,
    );
    p.rule(mid.x - 75., 661. - lift, 150.);
}

/// The inset belongs to the current reply page. Draw key names from the
/// live bindings, including when a lesson is read again after rebinding.
fn guide_panel(
    p: &mut Page,
    game: &Game,
    lesson: dungeon_core::tutorial::Lesson,
    replies: usize,
    ink: Color,
) {
    let page = lesson.page();
    let top = row(replies).position.y + 5.;
    let area = rect(LEFT, top, WIDTH, 646. - top);
    p.c.draw_rect(area, Color::from_rgba8(16, 32, 34, 255));
    p.outline(area, LINE);
    p.jewel(Vector2::new(LEFT + 16., top + 16.), 5., GOLD);
    p.heading(LEFT + 30., top + 23., &page.title, 19);
    let label = dungeon_core::tutorial::guide_label();
    p.fit_center(
        rect(LEFT + WIDTH - 222., top + 4., 214., 23.),
        &game.name_keys(label),
        14,
        JADE,
    );
    let step = (area.size.y - 36.) / page.controls.len() as f32;
    for (n, (key, explanation)) in page.controls.iter().enumerate() {
        let y = top + 32. + step * n as f32;
        let cap = rect(LEFT + 10., y, 214., step - 3.);
        p.c.draw_rect(cap, crate::front::RAISED);
        p.fit_center(cap, &game.name_keys(key), 15, LIGHT);
        let mut size = game.settings.font_size().min((step as i32 - 7).min(20));
        while size > 12
            && p.body
                .get_string_size_ex(explanation)
                .font_size(size + 4)
                .done()
                .x
                > WIDTH - 250.
        {
            size -= 1;
        }
        p.text(
            LEFT + 238.,
            cap.center().y + (size as f32 * 0.4).round(),
            explanation,
            size,
            ink,
        );
    }
}

/// A reply that is shown but cannot be given.
fn barred(next: &Next) -> bool {
    matches!(next, Next::Unavailable) || matches!(next, Next::Parley(o) if !o.live)
}

#[godot_api]
impl IControl for DialogueUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            page: None,
            roll: None,
            selected: 0,
            cart: false,
        }
    }

    fn process(&mut self, delta: f64) {
        if self.cart && self.base().is_visible() {
            let now = self.game.as_ref().unwrap().bind().anim_time;
            if crate::cart_ui::frame(now) != crate::cart_ui::frame(now - delta) {
                self.base_mut().queue_redraw();
            }
        }
    }

    fn draw(&mut self) {
        let (Some(d), Some(game)) = (&self.page, &self.game) else {
            return;
        };
        let game = game.bind();
        if self.cart {
            let mut p = Page::new(self.to_gd().upcast());
            crate::cart_ui::draw(&mut p, &game, d, self.selected);
            return;
        }
        let mut p = Page::overlay(self.to_gd().upcast());
        let size = game.settings.font_size();
        let ink = if game.settings.contrast {
            Color::WHITE
        } else {
            INK
        };
        // A greeting can include a whole errand. Grow upwards to keep the
        // reply numbers and mouse targets fixed at all three text sizes.
        let text_height = p
            .body
            .get_multiline_string_size_ex(&d.line)
            .width(WIDTH - 20.)
            .font_size(size + 6)
            .done()
            .y
            .ceil();
        let lift = reply_lift(d);
        let extra = (text_height - 58.).max(0.) + lift;
        let frame = rect(10., 316. - extra, 1260., 394. + extra);
        p.c.draw_rect(PAGE, Color::from_rgba8(9, 5, 14, 82));
        p.c.draw_rect(frame.grow(4.), Color::from_rgba8(7, 4, 9, 190));
        p.window(frame);
        portrait(&mut p, &game, d, (extra / 2.).round());
        p.paragraph(
            rect(LEFT + 10., 362. - extra, WIDTH - 20., text_height + 2.),
            &d.line,
            size + 2,
            ink,
        );
        p.rule(LEFT, TOP - 9. - lift, WIDTH);
        for (i, reply) in d.replies.iter().enumerate() {
            let mut at = row(i);
            at.position.y -= lift;
            let y = at.center().y + 6.;
            let hot = i == self.selected;
            if hot {
                p.c.draw_rect(at, SELECTED);
                p.c.draw_rect(rect(LEFT, at.position.y, 3., at.size.y), GOLD);
                p.jewel(Vector2::new(LEFT + 1., at.center().y), 5., GOLD);
            }
            p.text(LEFT + 13., y, &format!("{}.", i + 1), 18, GOLD);
            let mut start = LEFT + 40.;
            if let Some(check) = &reply.check {
                let tag = format!("[{}]", check.label);
                p.text(start, y, &tag, size, if hot { GOLD } else { JADE });
                start += p.body.get_string_size_ex(&tag).font_size(size + 4).done().x + 8.;
                p.center(
                    rect(LEFT + WIDTH - 57., at.position.y, 52., HEIGHT),
                    &format!("{}%", check.chance),
                    15,
                    if hot { LIGHT } else { JADE },
                );
            }
            let unavailable = barred(&reply.next);
            p.text(
                start,
                y,
                &reply.words,
                size,
                if unavailable {
                    FAINT
                } else if hot {
                    LIGHT
                } else {
                    ink
                },
            );
        }
        if let Portrait::Guide(Some(lesson)) = d.portrait {
            guide_panel(&mut p, &game, lesson, d.replies.len(), ink);
        }
        if !d.detail.is_empty() && self.roll.is_none() {
            let y = row(d.replies.len()).position.y + 21. - lift;
            p.paragraph(rect(LEFT + 10., y, WIDTH - 18., 94.), &d.detail, 15, FAINT);
            if let Some(Next::Parley(o)) = d.replies.get(self.selected).map(|r| &r.next) {
                p.text(
                    LEFT + 10.,
                    y + 94.,
                    &o.note,
                    15,
                    if o.live { GOLD } else { RED },
                );
            }
        }
        let hints = dungeon_core::hints::words();
        if let Some(roll) = &self.roll {
            let y = row(d.replies.len()).position.y + 32. - lift;
            let col = if roll.success { JADE } else { RED };
            p.paragraph(
                rect(LEFT + 10., y, WIDTH - 18., 74.),
                &roll.describe(),
                17,
                col,
            );
            let note = if d.detail.is_empty() {
                &hints.dialogue_recorded
            } else {
                &d.detail
            };
            p.text(LEFT + 10., y + 64., note, 16, FAINT);
        }
        p.c.draw_rect(rect(LEFT, 652., WIDTH, 1.), LINE);
        let controls = if game.world.silver_question().is_some()
            || game.world.road_waits()
            || stand_index(d).is_some()
        {
            &hints.divide_controls
        } else {
            &hints.dialogue_controls
        };
        p.text(LEFT + 8., 679., controls, 15, FAINT);
        if let Some(check) = d.replies.get(self.selected).and_then(|r| r.check.as_ref()) {
            let c = &game.world.player().character;
            let a = check.skill.attribute();
            let modifier = if check.modifier == 0 {
                String::new()
            } else {
                format!(" {:+}", check.modifier)
            };
            let sum = format!(
                "2d6 + {} {} + {} {}{modifier}    /    {} {}",
                a.name(),
                c.attribute(a),
                check.skill.name(),
                c.skill(check.skill),
                check.difficulty.name(),
                check.difficulty.target()
            );
            p.center(rect(LEFT + 490., 660., WIDTH - 490., 24.), &sum, 15, GOLD);
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(i) = self.hit(motion.get_position()) {
                if i != self.selected {
                    self.selected = i;
                    self.base_mut().queue_redraw();
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if !button.is_pressed() {
                return;
            }
            match button.get_button_index() {
                MouseButton::LEFT => {
                    if self.cart && crate::cart_ui::CLOSE.contains_point(button.get_position()) {
                        if let Some(mut game) = self.game.clone() {
                            game.call_deferred(
                                "choose_reply",
                                &[crate::cart_ui::DISMISS.to_variant()],
                            );
                        }
                        return;
                    }
                    if let (Some(index), Some(mut game)) =
                        (self.hit(button.get_position()), self.game.clone())
                    {
                        game.call_deferred("choose_reply", &[(index as i32).to_variant()]);
                    }
                }
                MouseButton::WHEEL_UP => self.cycle(-1),
                MouseButton::WHEEL_DOWN => self.cycle(1),
                _ => {}
            }
        }
    }
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

impl DialogueUi {
    pub fn follow(&mut self, line: String) {
        if let Some(page) = &mut self.page {
            page.line = line;
            page.replies.retain(|r| !matches!(r.next, Next::Follow(_)));
            self.selected = 0;
            self.base_mut().queue_redraw();
        }
    }

    pub fn show(&mut self, page: Dialogue, roll: Option<CheckResult>, cart: bool) {
        self.cart = cart;
        // The first reply that can be given.
        self.selected = page
            .replies
            .iter()
            .position(|r| !barred(&r.next))
            .unwrap_or(0);
        self.page = Some(page);
        self.roll = roll;
        self.base_mut().queue_redraw();
    }

    pub fn cycle(&mut self, step: i32) {
        if let Some(page) = &self.page {
            self.selected =
                (self.selected as i32 + step).rem_euclid(page.replies.len() as i32) as usize;
            self.base_mut().queue_redraw();
        }
    }

    fn hit(&self, point: Vector2) -> Option<usize> {
        let page = self.page.as_ref()?;
        if self.cart {
            return (0..page.replies.len()).find(|&n| crate::cart_ui::row(n).contains_point(point));
        }
        let point = point + Vector2::new(0., reply_lift(page));
        (0..page.replies.len()).find(|&n| row(n).contains_point(point))
    }

    pub fn choice(&self, index: i32) -> Option<Next> {
        if self.cart && index == crate::cart_ui::DISMISS {
            return Some(Next::Leave);
        }
        let i = if index < 0 {
            self.selected
        } else {
            index as usize
        };
        self.page.as_ref()?.replies.get(i).map(|r| r.next.clone())
    }

    /// The reply whose words hold these, for the test scripts.
    pub fn index_of(&self, words: &str) -> Option<i32> {
        let replies = &self.page.as_ref()?.replies;
        let at = replies.iter().position(|r| r.words.contains(words))?;
        Some(at as i32)
    }

    pub fn speaking_to_ghost(&self) -> bool {
        self.page
            .as_ref()
            .is_some_and(|p| matches!(p.portrait, Portrait::Ghost(..)))
    }

    pub fn summary(&self) -> String {
        let Some(d) = &self.page else {
            return String::new();
        };
        let roll = self
            .roll
            .as_ref()
            .map_or_else(String::new, |r| r.describe());
        let choices = d
            .replies
            .iter()
            .map(|r| format!("{:?}", r.next))
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            "{} | {} | {} | {} | {}",
            d.name,
            d.line,
            roll,
            self.selected + 1,
            choices
        )
    }

    fn offer_where(&self, matches: impl Fn(&dungeon_core::ParleyOffer) -> bool) -> Option<i32> {
        self.page
            .as_ref()?
            .replies
            .iter()
            .position(|r| matches!(&r.next, Next::Parley(o) if o.live && matches(o)))
            .map(|n| n as i32)
    }

    pub fn offer_index(&self, label: &str) -> Option<i32> {
        self.offer_where(|o| o.label.starts_with(label))
    }

    pub fn leave_index(&self) -> Option<i32> {
        if let Some(page) = &self.page {
            if let Some(i) = stand_index(page) {
                return Some(i);
            }
            // Return from the dig terms to the crew. Simply hiding this
            // page would leave the simulation waiting for a farewell.
            if let Some(i) = page
                .replies
                .iter()
                .position(|r| matches!(r.next, Next::Page(dungeon_core::dialogue::Topic::Crew(..))))
            {
                return Some(i as i32);
            }
            if matches!(page.portrait, Portrait::Guide(None)) {
                return page
                    .replies
                    .iter()
                    .position(|r| {
                        matches!(
                            r.next,
                            Next::Act(dungeon_core::Action::AnswerGuide(
                                dungeon_core::tutorial::Choice::Refuse
                            ))
                        )
                    })
                    .map(|n| n as i32);
            }
        }
        // Esc lets the king ride home, and he pays what he owes first.
        let farewell = self.page.as_ref().and_then(|page| {
            page.replies.iter().position(|r| {
                matches!(
                    r.next,
                    Next::Act(dungeon_core::Action::Audience(
                        dungeon_core::audience::Ask::Leave
                    ))
                )
            })
        });
        farewell
            .map(|n| n as i32)
            .or_else(|| self.offer_where(|o| o.approach == dungeon_core::Approach::Leave))
    }
}

// Esc refuses a demand. Only the explicit handover can give away a find.
fn stand_index(page: &Dialogue) -> Option<i32> {
    page.replies
        .iter()
        .position(|r| {
            matches!(
                r.next,
                Next::Act(dungeon_core::Action::AnswerWalker(
                    _,
                    dungeon_core::field_talk::Answer::Stand(_)
                ))
            )
        })
        .map(|i| i as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_answers_have_disjoint_targets_between_speech_and_controls() {
        for i in 0..8 {
            let r = row(i);
            assert!(r.position.y > TOP - 9. && r.end().y < 652.);
            assert_eq!(
                (0..8)
                    .filter(|&j| row(j).contains_point(r.center()))
                    .collect::<Vec<_>>(),
                vec![i]
            );
        }
    }
}
