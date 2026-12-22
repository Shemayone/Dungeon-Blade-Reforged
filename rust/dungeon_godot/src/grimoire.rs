//! The magic list uses a facing page for recipes. Keep the selected action and
//! the sacrifice prompt together so a different choice can never inherit consent.
use crate::camp_ui::Row;
use crate::front::{rect, Page, FAINT, GOLD, INK, LIGHT, LINE, RAISED, SELECTED};
use dungeon_core::ritual::RitualAction;
use dungeon_core::spells::{line, School};
use dungeon_core::Action;
use godot::prelude::*;

pub(crate) const SIZE: Vector2 = Vector2::new(1112., 576.);
pub(crate) const SWITCH: Rect2 = rect(890., 23., 194., 42.);
pub(crate) const ACCEPT: Rect2 = rect(630., 466., 422., 40.);
const TOP: f32 = 96.;
const SHOWN: usize = 15;
const ROW_H: f32 = 28.;
const ALERT: Color = Color::from_rgba8(255, 161, 130, 255);

pub(crate) struct Grimoire {
    pub kit: bool,
    pub details: Vec<Vec<String>>,
    first: usize,
    pub confirming: bool,
}

impl Grimoire {
    pub fn new(kit: bool, details: Vec<Vec<String>>) -> Self {
        Self {
            kit,
            details,
            first: 0,
            confirming: false,
        }
    }

    pub fn select(&mut self, n: usize) {
        self.confirming = false;
        // Scroll only at the two ends of the window. Moving the pointer
        // inside it must leave the row under the pointer in the same place.
        self.first = self.first.clamp((n + 1).saturating_sub(SHOWN), n);
    }

    fn row(&self, n: usize) -> Rect2 {
        rect(26., TOP + (n - self.first) as f32 * ROW_H, 546., ROW_H)
    }

    pub fn row_at(&self, at: Vector2, len: usize) -> Option<usize> {
        (self.first..(self.first + SHOWN).min(len)).find(|&n| self.row(n).contains_point(at))
    }

    pub fn draw(&self, page: &mut Page, rows: &[Row], selected: usize, means: &str, place: &str) {
        page.window(Rect2::new(Vector2::ZERO, SIZE));
        let (title, other) = if self.kit {
            (line("ritual_ui_kit"), line("ritual_ui_magic"))
        } else {
            (line("title"), line("ritual_ui_kit"))
        };
        page.heading(29., 39., title, 23);
        page.text(30., 65., place, 14, FAINT);
        page.text(604., 48., means, 14, INK);
        page.button(SWITCH, &format!("{other}   [Tab]"), 15, false);
        page.rule(24., 80., SIZE.x - 48.);
        for (i, row) in rows.iter().enumerate().skip(self.first).take(SHOWN) {
            let at = self.row(i);
            let hot = i == selected;
            if hot {
                page.c.draw_rect(at, SELECTED);
                page.outline(at, GOLD);
            } else if i % 2 == 0 {
                page.c.draw_rect(at, Color::from_rgba8(76, 97, 90, 34));
            }
            let col = if hot {
                LIGHT
            } else if row.live {
                INK
            } else {
                FAINT
            };
            let pos = at.position + Vector2::new(12., 20.);
            let mut size = 19;
            let measure = |s: &str, size| page.body.get_string_size_ex(s).font_size(size).done().x;
            let width = at.size.x - 24.;
            while size > 15 && measure(&row.label, size) + measure(&row.price, size) + 10. > width {
                size -= 1;
            }
            let price_w = measure(&row.price, size).min(width * 0.53);
            page.c
                .draw_string_ex(&page.body, pos, &row.label)
                .font_size(size)
                .width(width - price_w - 8.)
                .modulate(col)
                .done();
            page.c
                .draw_string_ex(
                    &page.body,
                    pos + Vector2::RIGHT * (width - price_w),
                    &row.price,
                )
                .font_size(size)
                .width(price_w + 1.)
                .modulate(if hot { GOLD } else { FAINT })
                .done();
        }
        let count = rows.len().max(1) as f32;
        let y = TOP + ROW_H * SHOWN as f32 * self.first as f32 / count;
        let h = ROW_H * SHOWN as f32 * (SHOWN as f32 / count).min(1.);
        page.c
            .draw_rect(rect(582., TOP, 3., ROW_H * SHOWN as f32), RAISED);
        page.c.draw_rect(rect(582., y, 3., h), LINE);
        if let Some(row) = rows.get(selected) {
            self.preview(page, row, &self.details[selected]);
        }
        page.rule(24., 530., SIZE.x - 48.);
        page.text(29., 556., line("ritual_ui_guide"), 14, FAINT);
        page.text(
            966.,
            556.,
            &format!("{} / {}", selected + 1, rows.len()),
            14,
            GOLD,
        );
    }

    fn preview(&self, page: &mut Page, row: &Row, details: &[String]) {
        let card = rect(600., TOP, 486., 420.);
        page.c.draw_rect(card, Color::from_rgba8(18, 30, 30, 236));
        page.outline(card, LINE);
        let mut sections: Vec<(&str, &str, Color)> = Vec::new();
        let warning;
        let mut show_button = false;
        let title = if let Action::Ritual(RitualAction::Prepare(rite, attr, _)) = row.act {
            let color = match rite.school() {
                School::Arcane => Color::from_rgba8(161, 217, 240, 255),
                School::Blood => ALERT,
                School::Necromancy => Color::from_rgba8(174, 218, 164, 255),
            };
            page.jewel(Vector2::new(620., TOP + 26.), 5., color);
            page.jewel(Vector2::new(1066., TOP + 26.), 5., color);
            for (i, text) in details.iter().enumerate() {
                if text.is_empty() {
                    continue;
                }
                let (heading, ink) = match i {
                    0 => (line("ritual_ui_effect"), INK),
                    1 => (line("ritual_ui_materials"), INK),
                    2 => ("", LIGHT),
                    _ => ("", ALERT),
                };
                sections.push((heading, text, ink));
            }
            if self.confirming {
                if let Some(attr) = attr {
                    warning = line("ritual_ui_warning").replace("{attribute}", attr.name());
                    sections.push(("", &warning, ALERT));
                }
            }
            show_button = row.live;
            rite.name()
        } else {
            let inspect = matches!(
                row.act,
                Action::Ritual(RitualAction::Kit(
                    dungeon_core::ritual_kit::KitAction::Inspect
                ))
            );
            sections.push(("", &row.note, if row.live || inspect { INK } else { ALERT }));
            if !row.price.is_empty() && !inspect {
                sections.push((line("ritual_ui_price"), &row.price, LIGHT));
            }
            &row.label
        };
        page.fit_center(rect(632., TOP + 6., 422., 38.), title, 21, GOLD);
        page.rule(624., TOP + 50., 438.);
        // Fit the whole cost, including tools and any blocked ingredients.
        let width = 434.;
        let limit = if show_button {
            ACCEPT.position.y - 6.
        } else {
            511.
        };
        let height = |s: &str, px| {
            page.body
                .get_multiline_string_size_ex(s)
                .width(width)
                .font_size(px)
                .done()
                .y
                .ceil()
        };
        let mut size = 19;
        let top = TOP + 60.;
        while size > 13
            && sections
                .iter()
                .map(|(h, s, _)| height(s, size) + 7. + if h.is_empty() { 0. } else { 21. })
                .sum::<f32>()
                > limit - top
        {
            size -= 1;
        }
        let mut y = top;
        for (heading, text, col) in sections {
            if !heading.is_empty() {
                page.text(
                    626.,
                    y + 15.,
                    heading,
                    13,
                    if col == ALERT { ALERT } else { GOLD },
                );
                y += 21.;
            }
            let baseline = page.body.get_ascent_ex().font_size(size).done();
            page.c
                .draw_multiline_string_ex(&page.body, Vector2::new(626., y + baseline), text)
                .width(width)
                .font_size(size)
                .modulate(col)
                .done();
            y += height(text, size) + 7.;
        }
        if show_button {
            let label = if self.confirming {
                "ritual_ui_confirm"
            } else {
                "ritual_ui_prepare"
            };
            page.button(ACCEPT, line(label), 16, self.confirming);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolling_keeps_the_action_under_the_cursor_and_revokes_consent() {
        let mut book = Grimoire::new(false, vec![]);
        book.select(28);
        let point = book.row(22).center();
        assert_eq!(book.row_at(point, 30), Some(22));
        book.confirming = true;
        book.select(22);
        assert!(!book.confirming);
        assert_eq!(book.row_at(point, 30), Some(22));
        assert_eq!(book.row_at(ACCEPT.center(), 30), None);
        assert_eq!(book.row_at(SWITCH.center(), 30), None);
    }
}
