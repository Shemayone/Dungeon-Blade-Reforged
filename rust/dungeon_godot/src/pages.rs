//! The written pages: the character sheet, the list of keys, and the pages
//! that end an expedition and the story. Each is laid out once, as pieces
//! with their places, in the largest letters up to the size the player
//! chose that let it fit, and [`PageUi`] draws the pieces. It sits in a
//! `PanelContainer`, which gives it its frame.
use dungeon_core::hints::{words, KeySection};
use dungeon_core::rules::{Attribute, MAX_RATING};
use dungeon_core::wound::Severity;
use dungeon_core::World;
use godot::classes::{Control, Font, IControl, Theme};
use godot::global::HorizontalAlignment;
use godot::prelude::*;

use crate::front::{capitalised, rect, Page, FAINT, GOLD, INK, LIGHT, LINE, RAISED, SELECTED};
use crate::game::Game;

/// The sheet stands beside the bars and beside a trader's list.
const SHEET: Vector2 = Vector2::new(464.0, 604.0);
const KEYS: Vector2 = Vector2::new(1140.0, 664.0);
const DEATH: Vector2 = Vector2::new(740.0, 580.0);
const ENDING: Vector2 = Vector2::new(860.0, 490.0);
/// No page goes under this, even if it then runs long.
const SMALLEST: i32 = 12;
/// The newest rumours the sheet repeats, if there is room.
const RUMOURS: usize = 6;

enum Piece {
    Text {
        at: Vector2,
        width: f32,
        words: String,
        px: i32,
        colour: Color,
        align: HorizontalAlignment,
        title: bool,
    },
    /// A raised card with an edge.
    Card(Rect2),
    /// A row of small squares, so many of them filled.
    Pips(Vector2, i32),
    Rule(f32, f32, f32),
    Face(Rect2, String),
}

/// A page being laid out from the top down.
pub(crate) struct Layout {
    pieces: Vec<Piece>,
    body: Gd<Font>,
    title: Gd<Font>,
    px: i32,
    width: f32,
    y: f32,
}

impl Layout {
    /// The page in the largest letters that fit it in `room`.
    fn fitted(
        theme: &Gd<Theme>,
        room: Vector2,
        px: i32,
        build: impl Fn(&mut Layout),
    ) -> Option<Layout> {
        let (body, title) = (
            theme.get_default_font()?,
            theme.get_font("title", "Control")?,
        );
        let mut size = px.max(SMALLEST);
        loop {
            let mut l = Layout {
                pieces: Vec::new(),
                body: body.clone(),
                title: title.clone(),
                px: size,
                width: room.x,
                y: 0.0,
            };
            build(&mut l);
            if l.y <= room.y || size == SMALLEST {
                return Some(l);
            }
            size -= 1;
        }
    }

    /// Words folded to a width; gives back how far down they reach.
    #[allow(clippy::too_many_arguments)]
    fn put(
        &mut self,
        (x, y): (f32, f32),
        width: f32,
        words: &str,
        px: i32,
        colour: Color,
        align: HorizontalAlignment,
        title: bool,
    ) -> f32 {
        let font = if title { &self.title } else { &self.body };
        let height = font
            .get_multiline_string_size_ex(words)
            .width(width)
            .font_size(px)
            .done()
            .y;
        let up = font.get_ascent_ex().font_size(px).done();
        self.pieces.push(Piece::Text {
            at: Vector2::new(x, y + up),
            width,
            words: words.to_string(),
            px,
            colour,
            align,
            title,
        });
        y + height
    }

    fn left(&mut self, at: (f32, f32), width: f32, words: &str, px: i32, colour: Color) -> f32 {
        self.put(
            at,
            width,
            words,
            px,
            colour,
            HorizontalAlignment::LEFT,
            false,
        )
    }

    fn right(&mut self, at: (f32, f32), width: f32, words: &str, px: i32, colour: Color) -> f32 {
        let side = HorizontalAlignment::RIGHT;
        self.put(at, width, words, px, colour, side, false)
    }

    /// A paragraph across the page, in the middle, and a gap under it.
    fn middle(&mut self, words: &str, colour: Color, gap: f32) {
        let (y, px, side) = (self.y, self.px, HorizontalAlignment::CENTER);
        self.y = self.put((0.0, y), self.width, words, px, colour, side, false) + gap;
    }

    fn head(&mut self, words: &str) {
        let (y, px, side) = (self.y, self.px + 14, HorizontalAlignment::CENTER);
        self.y = self.put((0.0, y), self.width, words, px, GOLD, side, true) + 8.0;
        self.rule(0.0, self.width);
    }

    fn rule(&mut self, x: f32, width: f32) {
        self.pieces.push(Piece::Rule(x, self.y + 6.0, width));
        self.y += 18.0;
    }

    /// A heading at the left and its words beside it.
    fn entry(&mut self, name: &str, words: &str, colour: Color) {
        let (y, px, side) = (self.y, self.px, self.px as f32 * 5.0);
        let a = self.left((0.0, y), side, name, px, GOLD);
        let b = self.left((side + 6.0, y), self.width - side - 6.0, words, px, colour);
        self.y = a.max(b) + 3.0;
    }

    /// Everything written on the page, for the test scripts.
    pub(crate) fn words(&self) -> String {
        let written: Vec<&str> = self
            .pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Text { words, .. } => Some(words.as_str()),
                _ => None,
            })
            .collect();
        written.join("\n")
    }

    fn size(&self) -> Vector2 {
        Vector2::new(self.width, self.y.ceil())
    }
}

/// The looter's sheet.
pub(crate) fn sheet(world: &World, theme: &Gd<Theme>, px: i32) -> Option<Layout> {
    Layout::fitted(theme, SHEET, px, |l| {
        let t = &words().sheet;
        let player = world.player();
        let ch = &player.character;
        let px = l.px;
        let line = l.body.get_height_ex().font_size(px).done();

        // Who it is, and how they feel.
        let face = rect(0.0, 0.0, 56.0, 56.0);
        let look = crate::figure::of_player(world);
        l.pieces.push(Piece::Card(face));
        l.pieces.push(Piece::Face(face, look));
        let room = l.width - 68.0;
        let trade = world.background().map_or("", |b| b.name());
        let below = l.left((68.0, 0.0), room, &player.name, px + 6, LIGHT);
        l.right((68.0, 4.0), room, &capitalised(trade), px, FAINT);
        let mood = dungeon_core::text::text()
            .camp
            .mood
            .replace("{feeling}", world.mood_label())
            .replace("{score}", &format!("{:+}", world.mood()))
            .replace("{modifier}", &format!("{:+}", ch.mood_check()));
        let below = l.left((68.0, below + 2.0), room, &mood, px, INK);
        l.y = below.max(56.0) + 8.0;

        // The attributes, each a card with its skills.
        let wide = (l.width - 8.0) / 2.0;
        let high = line * 4.0 + 12.0;
        for (n, a) in Attribute::ALL.into_iter().enumerate() {
            let x = (n % 2) as f32 * (wide + 8.0);
            let y = l.y;
            l.pieces.push(Piece::Card(rect(x, y, wide, high)));
            l.left((x + 8.0, y + 4.0), wide - 16.0, a.name(), px, GOLD);
            let value = ch.attribute(a);
            l.right(
                (x + 8.0, y + 4.0),
                wide - 16.0,
                &value.to_string(),
                px,
                LIGHT,
            );
            for (k, s) in a.skills().iter().enumerate() {
                let row = y + 6.0 + line * (k + 1) as f32;
                let rating = i32::from(ch.skill(*s));
                let colour = if rating > 0 { INK } else { FAINT };
                l.left((x + 8.0, row), wide - 16.0, s.name(), px, colour);
                l.right((x + 8.0, row), wide - 16.0, &rating.to_string(), px, colour);
                let pips = i32::from(MAX_RATING) as f32 * PIP;
                let at = Vector2::new(x + wide - 24.0 - pips, row + (line - 6.0) / 2.0);
                l.pieces.push(Piece::Pips(at, rating));
            }
            if n % 2 == 1 {
                l.y += high + 6.0;
            }
        }
        l.y += 2.0;

        // What follows from them.
        let (defence, parts) = world.defence(false);
        let (_, weapon) = world.wielded();
        let facts = [
            (
                &t.stamina,
                format!("{} of {}", player.stamina, player.stamina_max()),
            ),
            (&t.load, format!("{} stones", ch.carry_limit())),
            (&t.threshold, ch.wound_threshold().to_string()),
            (&t.initiative, ch.initiative().to_string()),
            (&t.nerve, world.nerve().to_string()),
            (&t.weapon, format!("{} + Strength", weapon.damage)),
        ];
        for (n, (name, value)) in facts.iter().enumerate() {
            let x = (n % 2) as f32 * (wide + 8.0) + 8.0;
            let y = l.y;
            l.left((x, y), wide - 16.0, name, px, FAINT);
            l.right((x, y), wide - 16.0, value, px, INK);
            if n % 2 == 1 {
                l.y += line + 1.0;
            }
        }
        l.rule(0.0, l.width);

        let parts: Vec<String> = std::iter::once("6".to_string())
            .chain(parts.iter().map(|m| format!("{} {:+}", m.label, m.value)))
            .collect();
        let shield = format!("{defence} ({})", parts.join(", "));
        l.entry(&t.defence, &shield, INK);
        l.entry(&t.wounds, &player.health.summary(), INK);
        let clock = dungeon_core::road::words();
        for (kind, template) in [
            (Severity::Light, &clock.recovery),
            (Severity::Serious, &clock.improving),
        ] {
            if let Some(due) = world.next_recovery(kind) {
                let note = template.replace("{time}", &dungeon_core::road::clock(due));
                l.entry("", &note, FAINT);
            }
        }
        let perks: Vec<&str> = ch.perks().iter().map(|p| p.name()).collect();
        if perks.is_empty() {
            l.entry(&t.perks, &t.no_perks, FAINT);
        } else {
            l.entry(&t.perks, &perks.join(", "), INK);
        }
        let camp = world.camp();
        if !camp.lessons.is_empty() {
            let learned: Vec<&str> = camp.lessons.iter().map(|s| s.name()).collect();
            l.entry(&t.lessons, &learned.join(", "), INK);
        }
        if !camp.retired.is_empty() {
            let names: Vec<&str> = camp.retired.iter().map(|r| r.name.as_str()).collect();
            l.entry(&t.retired, &names.join(", "), INK);
        }
        // The newest first, and no more than there is room for.
        for (n, r) in camp.rumours.iter().rev().take(RUMOURS).enumerate() {
            let face = match r.believed {
                Some(true) => format!(" {}", t.believed),
                Some(false) => format!(" {}", t.doubted),
                None => String::new(),
            };
            let said = format!("Day {}: {}{face}", r.day, r.text);
            let (kept, y) = (l.pieces.len(), l.y);
            l.entry(if n == 0 { &t.said } else { "" }, &said, FAINT);
            if l.y > SHEET.y {
                l.pieces.truncate(kept);
                l.y = y;
                break;
            }
        }
    })
}

/// The list of keys, with the keys the player bound.
pub(crate) fn keys(theme: &Gd<Theme>, px: i32, name: impl Fn(&str) -> String) -> Option<Layout> {
    Layout::fitted(theme, KEYS, px, |l| {
        let t = words();
        l.head(&t.keys_title);
        let top = l.y;
        let gap = 32.0;
        let wide = (l.width - gap) / 2.0;
        let ends = [&t.keys.0, &t.keys.1].map(|side| {
            let x = if std::ptr::eq(side, &t.keys.0) {
                0.0
            } else {
                wide + gap
            };
            side.iter()
                .fold(top, |y, part| section(l, part, (x, y), wide, &name))
        });
        l.y = ends[0].max(ends[1]) + 2.0;
        l.middle(&t.keys_foot, FAINT, 0.0);
    })
}

fn section(
    l: &mut Layout,
    part: &KeySection,
    (x, mut y): (f32, f32),
    wide: f32,
    name: &impl Fn(&str) -> String,
) -> f32 {
    let px = l.px;
    y = l.left((x, y), wide, &part.title, px + 3, GOLD) + 1.0;
    let side = px as f32 * 7.6;
    for (key, what) in &part.rows {
        let a = l.left((x, y), side, &name(key), px, LIGHT);
        let what = capitalised(&name(what));
        let b = l.left((x + side + 8.0, y), wide - side - 8.0, &what, px, INK);
        y = a.max(b);
    }
    y + 8.0
}

/// Reserve space for the recovery instructions even with several full bags.
fn gear_left(gear: &[String]) -> String {
    let t = &words().death;
    if gear.is_empty() {
        return capitalised(&t.nothing);
    }
    let mut used = 0;
    let shown = gear
        .iter()
        .take_while(|name| {
            used += name.chars().count() + 2;
            used <= 300
        })
        .count();
    let mut names = gear[..shown].join(", ");
    if shown < gear.len() {
        names.push_str(", ");
        names.push_str(&t.more.replace("{count}", &(gear.len() - shown).to_string()));
    }
    capitalised(&names)
}

/// A report of the final action, then the way back and the choice ahead.
pub(crate) fn death(
    report: &dungeon_core::legacy::Aftermath,
    theme: &Gd<Theme>,
    px: i32,
    bind: impl Fn(&str) -> String,
) -> Option<Layout> {
    let gear = gear_left(&report.gear);
    let plan = bind(report.choice);
    Layout::fitted(theme, DEATH, px, |l| {
        l.head(&report.title);
        l.middle(&report.cause, LIGHT, 3.0);
        l.middle(&report.when, FAINT, 8.0);
        l.middle(&report.moment, INK, 3.0);
        l.rule(0.0, l.width);
        l.middle(report.left, GOLD, 3.0);
        l.middle(&report.site, LIGHT, 3.0);
        l.middle(&gear, INK, 5.0);
        l.rule(0.0, l.width);
        l.middle(&report.remains, LIGHT, 10.0);
        l.middle(&plan, INK, 6.0);
        l.rule(0.0, l.width);
        l.middle(report.go_on, GOLD, 0.0);
    })
}

/// The story's ending, under its picture.
pub(crate) fn ending(
    sheet: &dungeon_core::ending::EndingSheet,
    theme: &Gd<Theme>,
    px: i32,
) -> Option<Layout> {
    let closing: Vec<&str> = [
        Some(&sheet.closing),
        sheet.her.as_ref(),
        sheet.reward.as_ref(),
    ]
    .into_iter()
    .flatten()
    .map(String::as_str)
    .collect();
    Layout::fitted(theme, ENDING, px, |l| {
        l.head(&capitalised(&sheet.title));
        l.middle(&sheet.text, INK, 10.0);
        l.middle(&closing.join(" "), INK, 10.0);
        l.middle(&sheet.after, INK, 8.0);
        l.rule(0.0, l.width);
        l.middle(&sheet.numbers, FAINT, 2.0);
        l.middle(&sheet.fallen, FAINT, 10.0);
        l.middle(&sheet.go_on, LIGHT, 0.0);
    })
}

/// From one pip to the next.
const PIP: f32 = 9.0;

/// Draws one laid out page.
#[derive(GodotClass)]
#[class(init, base=Control)]
pub(crate) struct PageUi {
    base: Base<Control>,
    pub game: Option<Gd<Game>>,
    layout: Option<Layout>,
}

#[godot_api]
impl IControl for PageUi {
    fn draw(&mut self) {
        let Some(l) = self.layout.take() else { return };
        let mut page = Page::overlay(self.to_gd().upcast());
        for piece in &l.pieces {
            match piece {
                Piece::Text {
                    at,
                    width,
                    words,
                    px,
                    colour,
                    align,
                    title,
                } => {
                    let font = if *title { &l.title } else { &l.body };
                    page.c
                        .draw_multiline_string_ex(font, *at, words.as_str())
                        .alignment(*align)
                        .width(*width)
                        .font_size(*px)
                        .modulate(*colour)
                        .done();
                }
                Piece::Card(area) => {
                    page.c.draw_rect(*area, RAISED);
                    page.outline(*area, LINE);
                }
                Piece::Pips(at, filled) => {
                    for n in 0..i32::from(MAX_RATING) {
                        let spot = Rect2::new(
                            *at + Vector2::new(n as f32 * PIP, 0.0),
                            Vector2::new(6.0, 6.0),
                        );
                        let on = n < *filled;
                        page.c
                            .draw_rect(spot, if on { GOLD } else { SELECTED.darkened(0.6) });
                    }
                }
                Piece::Rule(x, y, width) => page.rule(*x, *y, *width),
                Piece::Face(area, look) => {
                    if let Some(game) = &self.game {
                        game.bind().art.portrait(&mut page.c, look, *area);
                    }
                    page.outline(*area, GOLD);
                }
            }
        }
        self.layout = Some(l);
    }
}

impl PageUi {
    pub(crate) fn words(&self) -> String {
        self.layout.as_ref().map_or_else(String::new, Layout::words)
    }

    pub(crate) fn show_page(&mut self, layout: Option<Layout>) {
        let size = layout.as_ref().map_or(Vector2::ZERO, Layout::size);
        self.layout = layout;
        self.base_mut().set_custom_minimum_size(size);
        self.base_mut().queue_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_page_keeps_whole_names_and_room_for_the_way_back() {
        assert_eq!(gear_left(&[]), "Nothing");
        assert_eq!(gear_left(&["lamp".into(), "rope".into()]), "Lamp, rope");
        let full = vec!["a silver cup".to_string(); 100];
        let list = gear_left(&full);
        assert!(list.len() < 330);
        assert!(list.ends_with("cup, and 79 more"), "{list}");
    }
}
