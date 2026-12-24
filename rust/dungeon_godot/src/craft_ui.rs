//! The card beside a piece of jewelry or grave art under the pointer: how
//! it is made, what it is set with and what is pictured on it. The words
//! are `Item::craft_words`; nothing is decided here but where they stand.

use dungeon_core::Item;
use godot::prelude::*;

use crate::front::{self, Page};
use crate::inventory_ui::capitalised;
use crate::status_ui::{body, body_height};

const WIDTH: f32 = 400.0;
const EDGE: f32 = 14.0;
const TITLE: i32 = 17;

/// Draws the card for a thing shown at `beside`, on a panel whose corner is
/// at `corner` on the page: to the right of the thing, to its left where
/// there is no room, and never off the page. Nothing for a thing that has
/// nothing on it worth a word.
pub(crate) fn card(page: &mut Page, item: &Item, beside: Rect2, corner: Vector2) {
    let Some(words) = item.craft_words() else {
        return;
    };
    let words: Vec<(String, Color)> = words
        .into_iter()
        .zip([front::INK, front::LIGHT, front::INK])
        .collect();
    let inner = WIDTH - 2.0 * EDGE;
    let height = 42.0 + body_height(&page.body, &words, inner) + 8.0;
    let on_page = beside.position + corner;
    let right = on_page.x + beside.size.x + 10.0;
    let x = if right + WIDTH + 6.0 <= front::SIZE.x {
        right
    } else {
        (on_page.x - WIDTH - 10.0).max(6.0)
    };
    let y = on_page.y.min(front::SIZE.y - height - 6.0).max(6.0);
    let at = Vector2::new(x, y) - corner;
    let area = Rect2::new(at, Vector2::new(WIDTH, height));
    page.c.draw_rect(area, front::PANEL);
    page.outline(area, front::GOLD);
    page.fit_left(
        front::rect(at.x + EDGE, at.y + 8.0, inner, 22.0),
        &capitalised(item.display_name()),
        TITLE,
        front::GOLD,
    );
    body(page, &words, at + Vector2::new(EDGE, 38.0), inner);
}
