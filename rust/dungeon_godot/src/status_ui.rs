//! The states of the looter as icons: a row beside the bars, a card of
//! words under the pointer, and the whole list on a key. What each state
//! is called and does comes from `World::statuses`; nothing is decided
//! here but where it is drawn.

use dungeon_core::status::{headings, Status, StatusCard, Tone};
use godot::classes::{Control, Font, IControl, Texture2D};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::front::{self, Page};
use crate::game::Game;
use crate::hud_ui;

/// A frame of `ui/status.png` and its size on the screen.
const FRAME: f32 = 16.0;
const CELL: f32 = 36.0;
const STEP: f32 = CELL + 3.0;
/// The first row stands beside the bars, the rest under them.
const TOP: f32 = 64.0;
const LEFT: f32 = 6.0;
const NEXT_ROW: f32 = 108.0;

const GOOD: Color = Color::from_rgba8(112, 190, 96, 255);
const BAD: Color = Color::from_rgba8(214, 78, 58, 255);
const GROUND: Color = Color::from_rgba8(20, 16, 14, 236);

/// The card under the pointer.
const CARD_W: f32 = 410.0;
/// The window of the whole list, the strip of it the rows have, and its
/// two columns.
const WINDOW: Rect2 = front::rect(170.0, 60.0, 940.0, 600.0);
const ROWS_TOP: f32 = 124.0;
const ROWS_END: f32 = 612.0;
const EDGE: f32 = 200.0;
const COLUMN: f32 = 448.0;
const TEXT_W: f32 = 384.0;
const CLOSE: Rect2 = front::rect(1062.0, 78.0, 30.0, 30.0);

const NAME: i32 = 17;
const BODY: i32 = 14;

fn colour(tone: Tone) -> Color {
    match tone {
        Tone::Good => GOOD,
        Tone::Bad => BAD,
        Tone::Plain => front::GOLD,
    }
}

fn tone_name(tone: Tone) -> &'static str {
    let h = headings();
    match tone {
        Tone::Good => &h.good,
        Tone::Bad => &h.bad,
        Tone::Plain => &h.plain,
    }
}

/// Where the icons stand: `n` cells, first in the space from `beside` to
/// `right`, then in rows from `left`. With `first_only` the later rows
/// are covered by a panel. The second value is how many did not fit; the
/// last cell then tells that number in place of an icon.
fn places(
    n: usize,
    beside: f32,
    left: f32,
    right: f32,
    first_only: bool,
    rows: usize,
) -> (Vec<Vector2>, usize) {
    let mut out = Vec::new();
    for row in 0..if first_only { 1 } else { rows } {
        let from = if row == 0 { beside } else { left };
        let y = if row == 0 {
            TOP
        } else {
            NEXT_ROW + (row - 1) as f32 * STEP
        };
        let mut x = from;
        while x + CELL <= right {
            out.push(Vector2::new(x, y));
            x += STEP;
        }
    }
    let over = if n > out.len() {
        // The cell that tells the number hides one more.
        n + 1 - out.len().max(1)
    } else {
        0
    };
    out.truncate(n);
    (out, over)
}

/// The first row of each column, for rows of these heights.
fn columns(heights: &[f32], room: f32) -> Vec<usize> {
    let mut starts = vec![0];
    let mut used = 0.0;
    for (n, h) in heights.iter().enumerate() {
        if used + h > room && used > 0.0 {
            starts.push(n);
            used = 0.0;
        }
        used += h;
    }
    starts
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct StatusUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    /// Where each icon was last drawn; none for the cell with the number
    /// of the rest.
    cells: Vec<(Rect2, Option<Status>)>,
    /// The whole list stands open.
    open: bool,
    page: usize,
    page_count: usize,
    /// A status whose card is shown without a pointer, for the test
    /// scripts.
    pub(crate) pinned: Option<Status>,
}

#[godot_api]
impl IControl for StatusUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            cells: Vec::new(),
            open: false,
            page: 0,
            page_count: 1,
            pinned: None,
        }
    }

    fn draw(&mut self) {
        self.cells.clear();
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        if !game.playing || game.world.death().is_some() {
            self.open = false;
            return;
        }
        if game.wide_window() && !self.open {
            return;
        }
        let world = &game.world;
        let cards = world.statuses(game.stride());
        let sheet = game.art.sheet("ui/status");
        let mut page = Page::overlay(self.to_gd().upcast());

        let right = game
            .sheet_left()
            .map_or(hud_ui::MINI.position.x, |x| x.min(hud_ui::MINI.position.x))
            - 6.0;
        // Work in hand has its own bar under the others.
        let left = if world.task_progress().is_some() {
            LEFT + hud_ui::WORK_W + 6.0
        } else {
            LEFT
        };
        let (at, over) = places(
            cards.len(),
            LEFT + hud_ui::strip_width(world) + 6.0,
            left,
            right,
            game.inventory_visible(),
            3,
        );
        for (n, at) in at.iter().enumerate() {
            let area = Rect2::new(*at, Vector2::splat(CELL));
            if over > 0 && n + 1 == at_len(&cards, over) {
                page.c.draw_rect(area, GROUND);
                page.outline(area, front::LINE);
                let words = headings().more.replace("{n}", &over.to_string());
                page.center(area, &words, 13, front::INK);
                self.cells.push((area, None));
                break;
            }
            icon(&mut page, sheet.as_ref(), &cards[n], area);
            self.cells.push((area, Some(cards[n].status)));
        }

        if self.open {
            self.list(&mut page, sheet.as_ref(), &cards, &game);
            return;
        }
        // The right-click menu has the pointer to itself.
        if game.context_open() {
            return;
        }
        let pointer = self.base().get_local_mouse_position();
        let under = self
            .cells
            .iter()
            .find(|(area, s)| match self.pinned {
                Some(pinned) => *s == Some(pinned),
                None => area.contains_point(pointer),
            })
            .copied();
        if let Some((area, Some(status))) = under {
            if let Some(card) = cards.iter().find(|c| c.status == status) {
                page.outline(area.grow(2.0), front::LIGHT);
                self.card(&mut page, card, area, &game);
            }
        }
    }
}

/// Which cell, counted from one, tells how many icons are left out.
fn at_len(cards: &[StatusCard], over: usize) -> usize {
    cards.len() + 1 - over
}

/// One icon in its frame. The mark in the corner says good or bad by its
/// shape too: it points up or down.
fn icon(page: &mut Page, sheet: Option<&Gd<Texture2D>>, card: &StatusCard, area: Rect2) {
    let tone = card.status.tone();
    page.c.draw_rect(area, GROUND);
    if let Some(sheet) = sheet {
        let frame = Status::ALL.iter().position(|s| *s == card.status).unwrap();
        page.c.draw_texture_rect_region(
            sheet,
            area.grow(-2.0),
            front::rect(frame as f32 * FRAME, 0.0, FRAME, FRAME),
        );
    }
    page.outline(area, colour(tone));
    let corner = area.position;
    let points = match tone {
        Tone::Good => [(1.0, 9.0), (5.0, 2.0), (9.0, 9.0)],
        Tone::Bad => [(1.0, 2.0), (9.0, 2.0), (5.0, 9.0)],
        Tone::Plain => {
            return badge(page, card, area);
        }
    }
    .map(|(x, y)| corner + Vector2::new(x, y));
    page.c.draw_rect(
        Rect2::new(corner, Vector2::splat(11.0)),
        Color::from_rgba8(20, 16, 14, 255),
    );
    page.c
        .draw_colored_polygon(&PackedVector2Array::from(&points[..]), colour(tone));
    badge(page, card, area);
}

/// The turns left, or how many there are, in the lower corner.
fn badge(page: &mut Page, card: &StatusCard, area: Rect2) {
    let words = card.badge();
    if words.is_empty() {
        return;
    }
    let size = 15;
    let w = page
        .body
        .get_string_size_ex(&words)
        .font_size(size)
        .done()
        .x;
    let back = front::rect(area.end().x - w - 4.0, area.end().y - 14.0, w + 4.0, 14.0);
    page.c.draw_rect(back, Color::from_rgba8(10, 10, 10, 235));
    page.c
        .draw_string_ex(
            &page.body,
            Vector2::new(back.position.x + 2.0, back.end().y - 2.0),
            &words,
        )
        .font_size(size)
        .modulate(front::INK)
        .done();
}

/// How tall a paragraph is when folded into this width.
fn tall(font: &Gd<Font>, words: &str, width: f32, size: i32) -> f32 {
    font.get_multiline_string_size_ex(words)
        .width(width)
        .font_size(size + 4)
        .done()
        .y
}

/// The paragraphs of a card with their colours: what it is, what it
/// does, how it ends.
fn paragraphs(card: &StatusCard, game: &Game) -> Vec<(String, Color)> {
    let mut out = vec![(card.about.clone(), front::INK)];
    out.extend(card.effects.iter().map(|e| (e.clone(), front::LIGHT)));
    if !card.ends.is_empty() {
        out.push((format!("{}: {}", headings().ends, card.ends), front::FAINT));
    }
    out.retain(|(words, _)| !words.is_empty());
    for (words, _) in &mut out {
        *words = game.name_keys(words);
    }
    out
}

/// The name with its number, where there are several.
fn title(card: &StatusCard) -> String {
    match card.count {
        Some(n) if n > 1 => format!("{} ({n})", card.name),
        _ => card.name.clone(),
    }
}

/// Good or bad, and for how long.
fn tone_line(card: &StatusCard) -> String {
    let tone = tone_name(card.status.tone());
    match card.time_left() {
        Some(left) => format!("{tone}.  {left}"),
        None => tone.to_string(),
    }
}

/// Draws the paragraphs downward from `at`; the height they took.
pub(crate) fn body(page: &Page, words: &[(String, Color)], at: Vector2, width: f32) -> f32 {
    let mut y = 0.0;
    for (words, ink) in words {
        let h = tall(&page.body, words, width, BODY);
        let ascent = page.body.get_ascent_ex().font_size(BODY + 4).done();
        page.paragraph(
            front::rect(at.x, at.y + y + ascent, width, h),
            words,
            BODY,
            *ink,
        );
        y += h + 3.0;
    }
    y
}

pub(crate) fn body_height(font: &Gd<Font>, words: &[(String, Color)], width: f32) -> f32 {
    words
        .iter()
        .map(|(w, _)| tall(font, w, width, BODY) + 3.0)
        .sum()
}

impl StatusUi {
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_list(&mut self) {
        self.open = true;
        self.page = 0;
    }

    pub(crate) fn close_list(&mut self) {
        self.open = false;
    }

    /// A key while the list is open, by the action it stands for.
    pub(crate) fn list_key(&mut self, key: Key) {
        match key {
            Key::ESCAPE | Key::A | Key::ENTER | Key::KP_ENTER => self.open = false,
            Key::UP | Key::KP_8 | Key::PAGEUP | Key::KP_9 | Key::LEFT | Key::KP_4 => self.turn(-1),
            Key::DOWN | Key::KP_2 | Key::PAGEDOWN | Key::KP_3 | Key::RIGHT | Key::KP_6 => {
                self.turn(1)
            }
            _ => {}
        }
    }

    fn turn(&mut self, by: i32) {
        self.page = self
            .page
            .saturating_add_signed(by as isize)
            .min(self.page_count - 1);
    }

    /// A click. True when it was meant for the icons or the list, so that
    /// the ground under them is left alone.
    pub(crate) fn click(&mut self, button: MouseButton, point: Vector2) -> bool {
        if self.open {
            match button {
                MouseButton::WHEEL_UP => self.turn(-1),
                MouseButton::WHEEL_DOWN => self.turn(1),
                MouseButton::LEFT | MouseButton::RIGHT
                    if CLOSE.contains_point(point) || !WINDOW.contains_point(point) =>
                {
                    self.open = false
                }
                _ => {}
            }
            return true;
        }
        if matches!(button, MouseButton::LEFT | MouseButton::RIGHT)
            && self
                .cells
                .iter()
                .any(|(area, _)| area.contains_point(point))
        {
            self.open_list();
            return true;
        }
        false
    }

    /// What is drawn, for the test scripts.
    pub(crate) fn line(&self) -> String {
        let shown: Vec<&str> = self
            .cells
            .iter()
            .map(|(_, s)| s.map_or("more", |s| s.id()))
            .collect();
        format!(
            "shown {} list {} page {} of {}",
            shown.join(","),
            self.open,
            self.page + 1,
            self.page_count
        )
    }

    /// The middle of the icon of a status, for the test scripts.
    pub(crate) fn cell_of(&self, status: Status) -> Option<Vector2> {
        self.cells
            .iter()
            .find(|(_, s)| *s == Some(status))
            .map(|(area, _)| area.center())
    }

    /// The card under the pointer, below its icon.
    fn card(&self, page: &mut Page, card: &StatusCard, icon: Rect2, game: &Game) {
        let tone = card.status.tone();
        let words = paragraphs(card, game);
        let inner = CARD_W - 28.0;
        let foot = game.name_keys(&headings().hint);
        let h = 58.0 + body_height(&page.body, &words, inner) + 26.0;
        let x = icon.position.x.min(front::SIZE.x - CARD_W - 6.0);
        let area = front::rect(x, icon.end().y + 6.0, CARD_W, h);
        page.c.draw_rect(area, front::PANEL);
        page.outline(area, colour(tone));
        page.text(
            x + 14.0,
            area.position.y + 25.0,
            &title(card),
            NAME,
            colour(tone),
        );
        page.text(
            x + 14.0,
            area.position.y + 45.0,
            &tone_line(card),
            12,
            front::FAINT,
        );
        let at = Vector2::new(x + 14.0, area.position.y + 54.0);
        let used = body(page, &words, at, inner);
        page.text(x + 14.0, at.y + used + 18.0, &foot, 12, front::GOLD);
    }

    /// The whole list, a page at a time.
    fn list(
        &mut self,
        page: &mut Page,
        sheet: Option<&Gd<Texture2D>>,
        cards: &[StatusCard],
        game: &Game,
    ) {
        let h = headings();
        page.c
            .draw_rect(front::PAGE, Color::from_rgba8(0, 0, 0, 120));
        page.c.draw_rect(WINDOW, front::PANEL);
        page.window(WINDOW);
        page.heading(EDGE, 104.0, &h.title, 26);
        page.button(CLOSE, "x", 14, false);
        page.rule(EDGE, 114.0, 2.0 * COLUMN - 16.0);
        if cards.is_empty() {
            page.text(EDGE, ROWS_TOP + 34.0, &h.none, 15, front::INK);
        }
        let words: Vec<Vec<(String, Color)>> = cards.iter().map(|c| paragraphs(c, game)).collect();
        let heights: Vec<f32> = words
            .iter()
            .map(|w| 40.0 + body_height(&page.body, w, TEXT_W) + 14.0)
            .collect();
        let starts = columns(&heights, ROWS_END - ROWS_TOP);
        self.page_count = starts.len().div_ceil(2);
        self.page = self.page.min(self.page_count - 1);
        for side in 0..2 {
            let column = self.page * 2 + side;
            let Some(from) = starts.get(column).copied() else {
                break;
            };
            let to = starts.get(column + 1).copied().unwrap_or(cards.len());
            let left = EDGE + side as f32 * COLUMN;
            let x = left + CELL + 12.0;
            let mut y = ROWS_TOP + 6.0;
            for n in from..to {
                let card = &cards[n];
                let ink = colour(card.status.tone());
                icon(page, sheet, card, front::rect(left, y + 2.0, CELL, CELL));
                page.text(x, y + 15.0, &title(card), NAME, ink);
                page.text(x, y + 34.0, &tone_line(card), 12, front::FAINT);
                body(page, &words[n], Vector2::new(x, y + 40.0), TEXT_W);
                y += heights[n];
            }
        }
        let mut foot = game.name_keys(&h.controls);
        if self.page_count > 1 {
            foot = format!(
                "{}     {foot}",
                h.pages
                    .replace("{page}", &(self.page + 1).to_string())
                    .replace("{pages}", &self.page_count.to_string())
            );
        }
        page.text(EDGE, WINDOW.end().y - 22.0, &foot, 12, front::FAINT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons_fill_the_space_beside_the_bars_and_then_the_rows_below() {
        // Three fit beside the bars, six in a row under them.
        let right = LEFT + 6.0 * STEP;
        let beside = LEFT + 3.0 * STEP;
        let (at, over) = places(2, beside, LEFT, right, false, 3);
        assert_eq!((at.len(), over), (2, 0));
        assert_eq!(at[0], Vector2::new(beside, TOP));
        let (at, over) = places(15, beside, LEFT, right, false, 3);
        assert_eq!((at.len(), over), (15, 0));
        assert_eq!(at[3], Vector2::new(LEFT, NEXT_ROW));
        assert_eq!(at[9], Vector2::new(LEFT, NEXT_ROW + STEP));
        // No two of them touch.
        for (n, a) in at.iter().enumerate() {
            for b in &at[n + 1..] {
                assert!((a.x - b.x).abs() >= STEP || (a.y - b.y).abs() >= STEP);
            }
        }
        // What does not fit is counted: two icons and "+18", or fourteen
        // and "+6".
        assert_eq!(places(20, beside, LEFT, right, true, 3).1, 18);
        assert_eq!(places(20, beside, LEFT, right, false, 3).1, 6);
    }

    #[test]
    fn a_column_ends_before_the_row_that_does_not_fit() {
        assert_eq!(columns(&[], 100.0), [0]);
        assert_eq!(columns(&[40.0, 40.0, 40.0, 90.0], 100.0), [0, 2, 3]);
        assert_eq!(columns(&[140.0, 40.0], 100.0), [0, 1]);
    }

    /// The sheet has a frame for every status, and the script that draws
    /// it names them in the same order.
    #[test]
    fn the_sheet_follows_the_order_of_the_statuses() {
        let script = include_str!("../../../tools/art/status.py");
        let drawn: Vec<&str> = script
            .lines()
            .filter_map(|l| l.strip_prefix("    \"")?.split_once("\": "))
            .filter(|(_, rest)| rest.starts_with("\"\"\"") || rest.starts_with("_face("))
            .map(|(id, _)| id)
            .collect();
        let ids: Vec<&str> = Status::ALL.iter().map(|s| s.id()).collect();
        assert_eq!(drawn, ids);
        // Width and height stand at a fixed place in a PNG.
        let png = include_bytes!("../../../godot/art/ui/status.png");
        let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        assert_eq!((size(16), size(20)), (ids.len() as u32 * 16, 16));
    }
}
