//! The journal's two pages, a Tab apart: the leads, which are what the camp
//! has asked, the last heard of it and where to go, and what has been read,
//! each piece in full.
use dungeon_core::leads::{page_words, Lead};
use godot::prelude::*;

use crate::camp_ui::Row;
use crate::front::{rect, Page, FAINT, GOLD, INK, LIGHT, LINE, RAISED, SELECTED};

pub(crate) const SIZE: Vector2 = Vector2::new(1000., 520.);
pub(crate) const SWITCH: Rect2 = rect(740., 22., 234., 42.);
const TOP: f32 = 124.;
const ROW_H: f32 = 34.;
const LIST_W: f32 = 270.;
const CARD: Rect2 = rect(318., 108., 656., 348.);

pub(crate) struct LeadsPage {
    pub leads: Vec<Lead>,
}

impl LeadsPage {
    fn row(n: usize) -> Rect2 {
        rect(26., TOP + n as f32 * ROW_H, LIST_W, ROW_H - 2.)
    }

    pub fn row_at(&self, at: Vector2) -> Option<usize> {
        (0..self.leads.len()).find(|n| Self::row(*n).contains_point(at))
    }

    pub fn draw(&self, page: &mut Page, selected: usize) {
        let words = page_words();
        page.window(Rect2::new(Vector2::ZERO, SIZE));
        page.heading(29., 44., words.heading, 23);
        page.text(30., 70., words.intro, 14, FAINT);
        page.button(SWITCH, &format!("{}   [Tab]", words.read), 15, false);
        page.rule(24., 88., SIZE.x - 48.);
        page.c.draw_rect(CARD, Color::from_rgba8(18, 30, 30, 236));
        page.outline(CARD, LINE);
        let card = CARD.grow(-18.);
        let Some(lead) = self.leads.get(selected) else {
            page.paragraph(
                Rect2::new(card.position + Vector2::DOWN * 18., card.size),
                words.none,
                16,
                INK,
            );
            page.text(29., 496., words.guide, 14, FAINT);
            return;
        };
        for (n, l) in self.leads.iter().enumerate() {
            let at = Self::row(n);
            let hot = n == selected;
            page.c.draw_rect(at, if hot { SELECTED } else { RAISED });
            page.outline(at, if hot { GOLD } else { LINE });
            let mark = at.position + Vector2::new(16., at.size.y / 2.);
            page.jewel(mark, 6., if l.open { GOLD } else { LINE });
            if !l.open {
                page.jewel(mark, 3., RAISED);
            }
            let ink = match (hot, l.open) {
                (true, _) => LIGHT,
                (_, true) => INK,
                _ => FAINT,
            };
            page.text(at.position.x + 32., at.position.y + 22., &l.title, 15, ink);
        }
        let mut y = card.position.y + 16.;
        page.heading(card.position.x, y + 6., &lead.title, 19);
        if !lead.open {
            page.text(card.end().x - 90., y + 4., words.finished, 14, FAINT);
        }
        y += 34.;
        page.text(card.position.x, y, &lead.heard, 14, FAINT);
        y += 30.;
        let line = page.body.get_height_ex().font_size(19).done();
        for (n, clue) in lead.clues.iter().enumerate() {
            let left = if n == 0 { 0. } else { 18. };
            if n > 0 {
                page.jewel(Vector2::new(card.position.x + 6., y - 6.), 4., LINE);
            }
            let size = page
                .body
                .get_multiline_string_size_ex(clue)
                .width(card.size.x - left)
                .font_size(19)
                .done();
            page.paragraph(
                rect(
                    card.position.x + left,
                    y,
                    card.size.x - left,
                    size.y + line * 0.5,
                ),
                clue,
                15,
                if n == 0 { LIGHT } else { INK },
            );
            y += size.y + 9.;
        }
        page.text(29., 496., words.guide, 14, FAINT);
    }
}

/// Pieces listed at once on the page of what has been read.
const PIECES: usize = 10;
const PIECE_TOP: f32 = 108.;

/// What has been read, beside the whole of the chosen piece.
pub(crate) struct ReadPage<'a> {
    pub rows: &'a [Row],
    pub selected: usize,
    /// How much has been read.
    pub read: &'a str,
    /// Where the looter stands with what the camp is about.
    pub threads: &'a str,
}

impl ReadPage<'_> {
    fn first(selected: usize, rows: usize) -> usize {
        selected
            .saturating_sub(PIECES / 2)
            .min(rows.saturating_sub(PIECES))
    }

    fn piece(n: usize) -> Rect2 {
        rect(26., PIECE_TOP + n as f32 * 32., LIST_W, 30.)
    }

    pub fn row_at(at: Vector2, selected: usize, rows: usize) -> Option<usize> {
        let first = Self::first(selected, rows);
        (0..PIECES.min(rows))
            .find(|n| Self::piece(*n).contains_point(at))
            .map(|n| n + first)
    }

    pub fn draw(&self, page: &mut Page) {
        let words = page_words();
        page.window(Rect2::new(Vector2::ZERO, SIZE));
        page.heading(29., 44., words.read, 23);
        page.text(30., 70., self.read, 14, FAINT);
        page.button(SWITCH, &format!("{}   [Tab]", words.heading), 15, false);
        page.rule(24., 88., SIZE.x - 48.);
        page.c.draw_rect(CARD, Color::from_rgba8(18, 30, 30, 236));
        page.outline(CARD, LINE);
        let card = CARD.grow(-18.);
        let first = Self::first(self.selected, self.rows.len());
        for (n, row) in self.rows.iter().enumerate().skip(first).take(PIECES) {
            let at = Self::piece(n - first);
            let hot = n == self.selected;
            page.c.draw_rect(at, if hot { SELECTED } else { RAISED });
            page.outline(at, if hot { GOLD } else { LINE });
            let mut size = 15;
            while size > 9
                && page
                    .body
                    .get_string_size_ex(&row.label)
                    .font_size(size + 4)
                    .done()
                    .x
                    > at.size.x - 24.
            {
                size -= 1;
            }
            let ink = if hot { LIGHT } else { INK };
            page.text(
                at.position.x + 12.,
                at.position.y + 21.,
                &row.label,
                size,
                ink,
            );
        }
        if self.rows.len() > PIECES {
            let shown = format!("{} to {} of {}", first + 1, first + PIECES, self.rows.len());
            page.text(
                38.,
                PIECE_TOP + PIECES as f32 * 32. + 22.,
                &shown,
                13,
                FAINT,
            );
        }
        match self.rows.get(self.selected) {
            Some(row) => {
                page.heading(card.position.x, card.position.y + 22., &row.label, 19);
                let top = Vector2::DOWN * 58.;
                page.paragraph(
                    Rect2::new(card.position + top, card.size - top),
                    &row.note,
                    15,
                    INK,
                );
            }
            None => page.paragraph(
                Rect2::new(card.position + Vector2::DOWN * 18., card.size),
                words.unread,
                16,
                INK,
            ),
        }
        page.text(29., 480., self.threads, 14, INK);
        page.text(29., 502., words.guide_read, 13, FAINT);
    }
}
