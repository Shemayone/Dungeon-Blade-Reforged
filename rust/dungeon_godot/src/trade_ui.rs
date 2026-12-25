//! Trading over the counter: the trader's goods on the left, the
//! looter's pack on the right, and between them the counter with what is
//! to change hands and what it comes to at this visit's haggled prices.
//! Goods are dragged (or clicked) onto the pack to buy them, and the
//! pack's things onto the goods to sell them; nothing changes hands until
//! the deal is struck.

use dungeon_core::camp::silver;
use dungeon_core::trade::Ware;
use dungeon_core::{Deal, EquipSlot, ItemId, Trader, World};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::front::{self, capitalised, dialog, FAINT, GOLD, INK, LINE, RAISED, SELECTED};
use crate::game::Game;
use crate::inventory_ui::draw_item;

pub(crate) const SIZE: Vector2 = Vector2::new(1180.0, 640.0);
const PAD: f32 = 20.0;
const TOP: f32 = 106.0;
/// The trader's goods: tiles in rows.
const TILE: Vector2 = Vector2::new(66.0, 84.0);
const GOODS_COLS: usize = 6;
const GOODS_ROWS: usize = 5;
const GOODS: Rect2 = front::rect(PAD, TOP, 6.0 * 66.0, 5.0 * 84.0);
/// Where the three headings stand.
const HEADS: f32 = TOP - 8.0;
/// The counter between them.
const COUNTER: Rect2 = front::rect(PAD + 6.0 * 66.0 + 16.0, TOP, 300.0, 5.0 * 84.0);
const LINE_H: f32 = 20.0;
const LINES_SHOWN: usize = 11;
/// The looter's pack.
const PACK_X: f32 = PAD + 6.0 * 66.0 + 16.0 + 300.0 + 16.0;
/// The largest a cell of the pack is drawn, and how far down its grids,
/// with what is worn under them, may reach.
const CELL: f32 = 48.0;
const PACK_END: f32 = TOP + 5.0 * 84.0;
/// The buttons along the foot, the keys that do the same, and their words.
const BUTTONS: [(Rect2, Key, &str); 4] = [
    (button(0), Key::ENTER, "Strike the deal   [Enter]"),
    (button(1), Key::BACKSPACE, "Clear the counter   [Backspace]"),
    (button(2), Key::TAB, "Other dealings   [Tab]"),
    (button(3), Key::ESCAPE, "Walk away   [Esc]"),
];

const fn button(n: usize) -> Rect2 {
    front::rect(PAD + 4.0 + n as f32 * 284.0, 578.0, 280.0, 38.0)
}
const GOOD: Color = Color::from_rgba(0.56, 0.74, 0.5, 1.0);
const DEAR: Color = Color::from_rgba8(220, 110, 90, 255);
const BUYING: Color = Color::from_rgba8(240, 200, 110, 70);
const SELLING: Color = Color::from_rgba8(110, 200, 120, 80);

/// What the pointer is on or holds.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Thing {
    Ware(usize),
    Mine(ItemId),
    /// A line of the counter, by its place.
    Line(usize),
}

/// Where a thing is let go.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Goods,
    Counter,
    Pack,
    None,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct TradeUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    trader: Option<Trader>,
    pub(crate) buys: Vec<Deal>,
    pub(crate) sells: Vec<ItemId>,
    /// The first row of goods shown.
    scroll: usize,
    mouse: Vector2,
    pressed: Option<(Thing, Vector2)>,
    /// What the last strike said went wrong, if anything.
    pub(crate) note: String,
}

#[godot_api]
impl IControl for TradeUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            trader: None,
            buys: Vec::new(),
            sells: Vec::new(),
            scroll: 0,
            mouse: Vector2::ZERO,
            pressed: None,
            note: String::new(),
        }
    }

    fn draw(&mut self) {
        let (Some(game), Some(trader)) = (self.game.clone(), self.trader) else {
            return;
        };
        let game = game.bind();
        let world = &game.world;
        let art = &game.art;
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, col: Color| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at, s)
                    .font_size(size + 4)
                    .modulate(col)
                    .done();
            }
        };
        let right = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, col: Color| {
            if let Some(font) = &font {
                let w = font.get_string_size_ex(s).font_size(size + 4).done().x;
                c.draw_string_ex(font, at - Vector2::new(w, 0.0), s)
                    .font_size(size + 4)
                    .modulate(col)
                    .done();
            }
        };
        c.draw_style_box(&dialog(&self.base()), Rect2::new(Vector2::ZERO, SIZE));

        // ---- who, and what the looter has --------------------------------
        let person = trader.person();
        let title = match trader {
            Trader::Patron => world.patron_name(),
            _ => person.name.clone(),
        };
        text(
            &mut c,
            Vector2::new(PAD, 34.0),
            &capitalised(&title),
            22,
            GOLD,
        );
        right(
            &mut c,
            Vector2::new(SIZE.x - PAD, 34.0),
            &capitalised(&person.place),
            14,
            FAINT,
        );
        let mut means = format!("Your purse: {} silver", silver(world.purse()));
        let banked = world.camp().banked;
        if banked > 0 {
            means += &format!("   With the fence: {}", silver(banked));
        }
        text(&mut c, Vector2::new(PAD, 58.0), &means, 15, INK);
        text(
            &mut c,
            Vector2::new(PAD, 78.0),
            &bargain_words(world, trader),
            13,
            FAINT,
        );

        let wares = world.wares(trader);
        let held = self.held();
        let market = &dungeon_core::text::text().camp.market;
        let specialty = trader.specialty();

        // ---- the goods ---------------------------------------------------
        text(
            &mut c,
            Vector2::new(GOODS.position.x, HEADS),
            if specialty.is_some() {
                &market[0]
            } else {
                "Their goods"
            },
            13,
            GOLD,
        );
        for (n, ware) in wares.iter().enumerate() {
            let Some(rect) = self.ware_rect(n) else {
                continue;
            };
            let hot = rect.contains_point(self.mouse) && self.pressed.is_none();
            let count = self.buys.iter().filter(|d| **d == ware.offer.deal).count();
            c.draw_rect(rect, if hot { SELECTED } else { RAISED });
            if count > 0 {
                c.draw_rect(rect, BUYING);
            }
            c.draw_rect_ex(rect, if hot || count > 0 { GOLD } else { LINE })
                .filled(false)
                .width(1.0)
                .done();
            let pic = Rect2::new(
                rect.position + Vector2::new(5.0, 4.0),
                Vector2::splat(TILE.x - 10.0),
            );
            if held != Some(Thing::Ware(n)) {
                draw_item(&mut c, art, &ware.item, pic);
            }
            let price = ware.offer.price.map_or(String::new(), silver);
            text(
                &mut c,
                rect.position + Vector2::new(5.0, TILE.y - 7.0),
                &price,
                11,
                if ware.offer.price.unwrap_or(0) > world.funds() {
                    DEAR
                } else {
                    INK
                },
            );
            if count > 0 {
                right(
                    &mut c,
                    rect.position + Vector2::new(TILE.x - 4.0, 14.0),
                    &format!("x{count}"),
                    11,
                    GOLD,
                );
            }
        }
        if let Some(lines) = specialty {
            let mut page = front::Page::overlay(self.to_gd().upcast());
            let x = GOODS.position.x;
            let width = GOODS.size.x;
            let y = if wares.is_empty() {
                let center = GOODS.center();
                page.c.draw_rect(GOODS, Color::from_rgba8(14, 22, 22, 200));
                page.outline(GOODS, LINE);
                let sheet = crate::art::Art::trader_sheet(trader, world);
                if let Some(texture) = art.sheet(sheet) {
                    let at = Vector2::new(center.x - 96., TOP + 44.);
                    page.c.draw_texture_rect_region(
                        &texture,
                        Rect2::new(at, Vector2::splat(192.)),
                        Rect2::new(Vector2::ZERO, Vector2::splat(64.)),
                    );
                }
                page.rule(x + 54., TOP + 258., width - 108.);
                TOP + 280.
            } else {
                page.text(x, TOP + TILE.y - 7., &market[1], 13, GOLD);
                TOP
            };
            for (i, line) in lines.lines().enumerate() {
                let area = front::rect(x, y + 24. * i as f32, width, 24.);
                page.center(area, line, 12, if i == 0 { INK } else { GOLD });
            }
        } else if wares.is_empty() {
            text(
                &mut c,
                GOODS.position + Vector2::new(4.0, 20.0),
                "Nothing laid out. Drop what you would sell here.",
                13,
                FAINT,
            );
        }
        let rows = wares.len().div_ceil(GOODS_COLS);
        if rows > self.goods_rows() {
            text(
                &mut c,
                Vector2::new(GOODS.position.x + 90.0, HEADS),
                &format!(
                    "Rows {} to {} of {} (wheel)",
                    self.scroll + 1,
                    (self.scroll + self.goods_rows()).min(rows),
                    rows
                ),
                12,
                FAINT,
            );
        }

        // ---- the counter -------------------------------------------------
        text(
            &mut c,
            Vector2::new(COUNTER.position.x, HEADS),
            "On the counter",
            13,
            GOLD,
        );
        c.draw_rect(COUNTER, Color::from_rgba8(14, 22, 22, 200));
        c.draw_rect_ex(COUNTER, LINE)
            .filled(false)
            .width(1.0)
            .done();
        let lines = self.counter_lines(world, &wares);
        for (n, (label, price, pays)) in lines.iter().enumerate().take(LINES_SHOWN) {
            let at = Vector2::new(COUNTER.position.x + 8.0, COUNTER.position.y + 6.0)
                + Vector2::new(0.0, n as f32 * LINE_H);
            let area = Rect2::new(
                at - Vector2::new(4.0, 2.0),
                Vector2::new(COUNTER.size.x - 8.0, LINE_H),
            );
            if area.contains_point(self.mouse) {
                c.draw_rect(area, SELECTED);
            }
            text(
                &mut c,
                at + Vector2::new(0.0, 13.0),
                &capitalised(label),
                12,
                INK,
            );
            right(
                &mut c,
                at + Vector2::new(COUNTER.size.x - 16.0, 13.0),
                price,
                12,
                if *pays { GOOD } else { INK },
            );
        }
        if lines.len() > LINES_SHOWN {
            text(
                &mut c,
                COUNTER.position + Vector2::new(8.0, 6.0 + LINES_SHOWN as f32 * LINE_H + 12.0),
                &format!("and {} more", lines.len() - LINES_SHOWN),
                12,
                FAINT,
            );
        }
        if lines.is_empty() {
            text(
                &mut c,
                COUNTER.position + Vector2::new(8.0, 20.0),
                "Drag goods onto your pack to buy,",
                12,
                FAINT,
            );
            text(
                &mut c,
                COUNTER.position + Vector2::new(8.0, 40.0),
                "your things onto theirs to sell.",
                12,
                FAINT,
            );
            text(
                &mut c,
                COUNTER.position + Vector2::new(8.0, 60.0),
                "A click does as well. A right click",
                12,
                FAINT,
            );
            text(
                &mut c,
                COUNTER.position + Vector2::new(8.0, 80.0),
                "takes one back.",
                12,
                FAINT,
            );
        }
        // The sums.
        let r = world.reckon(trader, &self.buys, &self.sells);
        let foot = COUNTER.position.y + COUNTER.size.y - 76.0;
        c.draw_line(
            Vector2::new(COUNTER.position.x + 6.0, foot),
            Vector2::new(COUNTER.position.x + COUNTER.size.x - 6.0, foot),
            LINE,
        );
        let sums = [
            ("Buying", format!("{} silver", silver(r.buying)), INK),
            ("Selling", format!("{} silver", silver(r.selling)), GOOD),
        ];
        for (n, (label, value, col)) in sums.iter().enumerate() {
            let y = foot + (n + 1) as f32 * if r.shares == 0 { 18.0 } else { 14.0 };
            text(
                &mut c,
                Vector2::new(COUNTER.position.x + 8.0, y),
                label,
                12,
                FAINT,
            );
            right(
                &mut c,
                Vector2::new(COUNTER.position.x + COUNTER.size.x - 8.0, y),
                value,
                12,
                *col,
            );
        }
        if r.shares > 0 {
            right(
                &mut c,
                Vector2::new(COUNTER.position.x + COUNTER.size.x - 8.0, foot + 43.0),
                &dungeon_core::burglars::share_total(r.shares),
                12,
                GOLD,
            );
        }
        let (label, value, col) = match r.net() {
            0 => ("Even", String::new(), INK),
            n if n > 0 => (
                "You pay",
                format!("{} silver", silver(n as u32)),
                if r.covered { GOLD } else { DEAR },
            ),
            n => ("You get", format!("{} silver", silver((-n) as u32)), GOOD),
        };
        text(
            &mut c,
            Vector2::new(COUNTER.position.x + 8.0, foot + 64.0),
            label,
            15,
            GOLD,
        );
        right(
            &mut c,
            Vector2::new(COUNTER.position.x + COUNTER.size.x - 8.0, foot + 64.0),
            &value,
            15,
            col,
        );

        // ---- the pack ----------------------------------------------------
        text(&mut c, Vector2::new(PACK_X, HEADS), "Your pack", 13, GOLD);
        let side = self.cell(world);
        for (cells, origin) in self.pack_grids(world) {
            let (w, h) = (world.container(cells).width, world.container(cells).height);
            for y in 0..h {
                for x in 0..w {
                    let cell = Rect2::new(
                        origin + Vector2::new(x as f32, y as f32) * side,
                        Vector2::splat(side),
                    );
                    c.draw_rect(cell, RAISED);
                    c.draw_rect_ex(cell, LINE).filled(false).width(1.0).done();
                }
            }
        }
        for (id, rect) in self.mine(world) {
            let bid = world.bid(trader, id);
            let selling = self.sells.contains(&id);
            if held != Some(Thing::Mine(id)) {
                let it = world.item(id);
                draw_item(&mut c, art, it, rect.grow(-2.0));
            }
            if selling {
                c.draw_rect(rect, SELLING);
                c.draw_rect_ex(rect, GOOD).filled(false).width(2.0).done();
            } else if bid.is_none() {
                c.draw_rect(rect, Color::from_rgba8(0, 0, 0, 110));
                if world.bid_refusal(trader, id).is_some() {
                    c.draw_rect_ex(rect, DEAR).filled(false).width(2.0).done();
                }
            } else if specialty.is_some() {
                c.draw_rect_ex(rect, GOOD).filled(false).width(1.0).done();
            }
            if rect.contains_point(self.mouse) && self.pressed.is_none() {
                c.draw_rect_ex(rect, GOLD).filled(false).width(1.0).done();
            }
        }
        let worn_top = self.worn_top(world);
        text(
            &mut c,
            Vector2::new(PACK_X, worn_top - 6.0),
            "Worn and in hand",
            12,
            FAINT,
        );

        // ---- what the pointer is on, and the keys --------------------------
        let about = if !self.note.is_empty() {
            self.note.clone()
        } else {
            self.about(world, &wares)
        };
        if let Some(font) = &font {
            c.draw_multiline_string_ex(font, Vector2::new(PAD, GOODS.end().y + 26.0), &about)
                .width(SIZE.x - 2.0 * PAD)
                .font_size(15)
                .max_lines(2)
                .modulate(INK)
                .done();
        }
        let mut page = front::Page::overlay(self.to_gd().upcast());
        let busy = !self.buys.is_empty() || !self.sells.is_empty();
        for (area, key, words) in BUTTONS {
            let hot = area.contains_point(self.mouse) && self.pressed.is_none();
            if !busy && matches!(key, Key::ENTER | Key::BACKSPACE) {
                // Nothing on the counter to strike or to clear.
                page.outline(area, LINE);
                page.center(area, words, 15, FAINT);
            } else {
                page.button(area, words, 15, hot);
            }
        }

        // What is held follows the pointer.
        if let Some((thing, _)) = self
            .pressed
            .filter(|(_, at)| at.distance_to(self.mouse) > 6.0)
        {
            let size = Vector2::splat(48.0);
            let at = Rect2::new(self.mouse - size / 2.0, size);
            match thing {
                Thing::Ware(n) => {
                    if let Some(ware) = wares.get(n) {
                        draw_item(&mut c, art, &ware.item, at);
                    }
                }
                Thing::Mine(id) => draw_item(&mut c, art, world.item(id), at),
                Thing::Line(_) => {}
            }
        } else if self.pressed.is_none() {
            let shown = match self.thing_at(self.mouse) {
                Some(Thing::Ware(n)) => wares.get(n).map(|w| &w.item).zip(self.ware_rect(n)),
                Some(Thing::Mine(id)) => {
                    let mut mine = self.mine(world).into_iter();
                    mine.find(|(i, _)| *i == id)
                        .map(|(_, area)| (world.item(id), area))
                }
                _ => None,
            };
            if let Some((item, area)) = shown {
                let mut page = crate::front::Page::overlay(self.to_gd().upcast());
                let corner = self.base().get_position();
                crate::craft_ui::card(&mut page, item, area, corner);
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.note.clear();
            self.mouse = motion.get_position();
            self.base_mut().queue_redraw();
            return;
        }
        let Ok(button) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        self.mouse = button.get_position();
        match button.get_button_index() {
            MouseButton::LEFT if button.is_pressed() => {
                if let Some((_, key, _)) = BUTTONS
                    .iter()
                    .find(|(r, _, _)| r.contains_point(self.mouse))
                {
                    // Deferred: the game comes back here to redraw.
                    if let Some(mut game) = self.game.clone() {
                        game.call_deferred("trade_press", &[key.ord().to_variant()]);
                    }
                    return;
                }
                self.note.clear();
                self.pressed = self.thing_at(self.mouse).map(|t| (t, self.mouse));
            }
            MouseButton::LEFT => {
                if let Some((thing, from)) = self.pressed.take() {
                    let clicked = from.distance_to(self.mouse) <= 6.0;
                    self.let_go(
                        thing,
                        if clicked {
                            None
                        } else {
                            Some(self.side_at(self.mouse))
                        },
                    );
                }
            }
            MouseButton::RIGHT if button.is_pressed() => {
                if let Some(thing) = self.thing_at(self.mouse) {
                    self.take_back(thing);
                }
            }
            MouseButton::WHEEL_UP if button.is_pressed() => {
                self.scroll = self.scroll.saturating_sub(1);
            }
            MouseButton::WHEEL_DOWN if button.is_pressed() => {
                let rows = self.wares().len().div_ceil(GOODS_COLS);
                if self.scroll + self.goods_rows() < rows {
                    self.scroll += 1;
                }
            }
            _ => {}
        }
        self.base_mut().queue_redraw();
    }
}

impl TradeUi {
    pub(crate) fn open(&mut self, trader: Trader) {
        if self.trader != Some(trader) {
            self.buys.clear();
            self.sells.clear();
            self.scroll = 0;
        }
        self.trader = Some(trader);
        self.note.clear();
        self.pressed = None;
        self.base_mut().queue_redraw();
    }

    pub(crate) fn close(&mut self) {
        self.trader = None;
        self.buys.clear();
        self.sells.clear();
        self.pressed = None;
    }

    pub(crate) fn trader(&self) -> Option<Trader> {
        self.trader
    }

    /// Clears the counter.
    pub(crate) fn clear(&mut self) {
        self.buys.clear();
        self.sells.clear();
        self.note.clear();
        self.base_mut().queue_redraw();
    }

    /// Drops what is no longer carried or no longer on offer, after a
    /// deal or a change in the pack.
    pub(crate) fn tidy(&mut self, world: &World) {
        let Some(trader) = self.trader else { return };
        self.sells.retain(|id| world.bid(trader, *id).is_some());
        let offered: Vec<Deal> = world.wares(trader).iter().map(|w| w.offer.deal).collect();
        self.buys.retain(|d| offered.contains(d));
        self.scroll = self.scroll.min(
            offered
                .len()
                .div_ceil(GOODS_COLS)
                .saturating_sub(self.goods_rows()),
        );
        self.base_mut().queue_redraw();
    }

    fn held(&self) -> Option<Thing> {
        self.pressed
            .filter(|(_, at)| at.distance_to(self.mouse) > 6.0)
            .map(|(t, _)| t)
    }

    fn wares(&self) -> Vec<Ware> {
        match (&self.game, self.trader) {
            (Some(game), Some(trader)) => game.bind().world.wares(trader),
            _ => Vec::new(),
        }
    }

    // The top row at a specialist stays clear for their terms.
    fn goods_rows(&self) -> usize {
        GOODS_ROWS - usize::from(self.trader.and_then(Trader::specialty).is_some())
    }

    fn ware_rect(&self, n: usize) -> Option<Rect2> {
        let (col, row) = (n % GOODS_COLS, n / GOODS_COLS);
        if row < self.scroll || row >= self.scroll + self.goods_rows() {
            return None;
        }
        Some(Rect2::new(
            GOODS.position
                + Vector2::new(
                    col as f32 * TILE.x,
                    (row - self.scroll + GOODS_ROWS - self.goods_rows()) as f32 * TILE.y,
                ),
            TILE - Vector2::splat(4.0),
        ))
    }

    /// How large a cell of the pack is drawn: a bag with many rows takes
    /// smaller ones, so that what is worn still fits under it.
    fn cell(&self, world: &World) -> f32 {
        let grids = [world.player_bag(), Some(world.belt())];
        let rows: u32 = grids
            .into_iter()
            .flatten()
            .map(|id| world.container(id).height)
            .sum();
        // One more row for what is worn, and the gaps between them.
        ((PACK_END - TOP - 46.0) / (rows + 1) as f32)
            .floor()
            .min(CELL)
    }

    /// The pack's grids and where each is drawn: the bag, then the belt.
    fn pack_grids(&self, world: &World) -> Vec<(dungeon_core::ContainerId, Vector2)> {
        let side = self.cell(world);
        let mut out = Vec::new();
        let mut y = TOP;
        for id in [world.player_bag(), Some(world.belt())]
            .into_iter()
            .flatten()
        {
            out.push((id, Vector2::new(PACK_X, y)));
            y += world.container(id).height as f32 * side + 10.0;
        }
        out
    }

    fn worn_top(&self, world: &World) -> f32 {
        let side = self.cell(world);
        let grids = self.pack_grids(world);
        grids.last().map_or(TOP, |(id, at)| {
            at.y + world.container(*id).height as f32 * side + 26.0
        })
    }

    /// The middle of a carried thing of a kind, or of a button by its first
    /// words, on the page.
    pub(crate) fn point_of(&self, world: &World, name: &str) -> Option<Vector2> {
        if let Some((area, ..)) = BUTTONS.iter().find(|(.., words)| words.starts_with(name)) {
            return Some(area.center() + self.base().get_position());
        }
        let (_, area) = self
            .mine(world)
            .into_iter()
            .find(|(id, _)| world.item(*id).kind.name() == name)?;
        Some(area.center() + self.base().get_position())
    }

    /// The looter's things and where each is drawn: in the bag and belt
    /// as they lie, and what is worn or held in a row under them.
    fn mine(&self, world: &World) -> Vec<(ItemId, Rect2)> {
        let side = self.cell(world);
        let mut out = Vec::new();
        for (id, origin) in self.pack_grids(world) {
            for (item, x, y) in world.container(id).items() {
                let (w, h) = world.item_size(item);
                out.push((
                    item,
                    Rect2::new(
                        origin + Vector2::new(x as f32, y as f32) * side,
                        Vector2::new(w as f32, h as f32) * side,
                    ),
                ));
            }
        }
        let top = self.worn_top(world);
        let per_row = ((SIZE.x - PAD - PACK_X) / (side + 4.0)).floor().max(1.0) as usize;
        let worn = EquipSlot::ALL
            .into_iter()
            .filter(|s| *s != EquipSlot::Bag)
            .filter_map(|s| world.player().equipment[s.index()]);
        for (n, item) in worn.enumerate() {
            let (col, row) = (n % per_row, n / per_row);
            out.push((
                item,
                Rect2::new(
                    Vector2::new(
                        PACK_X + col as f32 * (side + 4.0),
                        top + row as f32 * (side + 4.0),
                    ),
                    Vector2::splat(side),
                ),
            ));
        }
        out
    }

    /// The counter's lines: what is bought (grouped), then what is sold.
    fn counter_lines(&self, world: &World, wares: &[Ware]) -> Vec<(String, String, bool)> {
        let Some(trader) = self.trader else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut seen: Vec<Deal> = Vec::new();
        for deal in &self.buys {
            if seen.contains(deal) {
                continue;
            }
            seen.push(*deal);
            let count = self.buys.iter().filter(|d| *d == deal).count();
            if let Some(ware) = wares.iter().find(|w| w.offer.deal == *deal) {
                let each = ware.offer.price.unwrap_or(0);
                let label = if count > 1 {
                    format!("{} x{count}", ware.offer.label)
                } else {
                    ware.offer.label.clone()
                };
                out.push((label, silver(each * count as u32), false));
            }
        }
        for id in &self.sells {
            if let Some((price, _)) = world.bid(trader, *id) {
                let worn = matches!(
                    world.item(*id).location,
                    dungeon_core::ItemLocation::Equipped(_)
                );
                out.push((
                    format!(
                        "Sell the {}{}",
                        world.item(*id).display_name(),
                        if worn { " (worn)" } else { "" }
                    ),
                    format!("+{}", silver(price)),
                    true,
                ));
            }
        }
        out
    }

    /// The counter line under a point, by its place among the lines.
    fn line_at(&self, at: Vector2) -> Option<usize> {
        if !COUNTER.contains_point(at) {
            return None;
        }
        let n = ((at.y - COUNTER.position.y - 4.0) / LINE_H).floor();
        (n >= 0.0 && (n as usize) < LINES_SHOWN).then_some(n as usize)
    }

    fn thing_at(&self, at: Vector2) -> Option<Thing> {
        let game = self.game.as_ref()?.bind();
        let world = &game.world;
        let wares = world.wares(self.trader?);
        if let Some(n) =
            (0..wares.len()).find(|n| self.ware_rect(*n).is_some_and(|r| r.contains_point(at)))
        {
            return Some(Thing::Ware(n));
        }
        if let Some((id, _)) = self
            .mine(world)
            .into_iter()
            .find(|(_, r)| r.contains_point(at))
        {
            return Some(Thing::Mine(id));
        }
        let lines = self.counter_lines(world, &wares).len();
        self.line_at(at).filter(|n| *n < lines).map(Thing::Line)
    }

    fn side_at(&self, at: Vector2) -> Side {
        if GOODS.contains_point(at) {
            Side::Goods
        } else if COUNTER.contains_point(at) {
            Side::Counter
        } else if at.x >= PACK_X - 8.0 && at.y >= TOP - 8.0 && at.y < SIZE.y - 50.0 {
            Side::Pack
        } else {
            Side::None
        }
    }

    /// A thing let go: on a click (`None`) or dropped on a side.
    fn let_go(&mut self, thing: Thing, dropped: Option<Side>) {
        match (thing, dropped) {
            (Thing::Ware(n), None | Some(Side::Pack | Side::Counter)) => self.buy(n),
            (Thing::Mine(id), None) => {
                if self.sells.contains(&id) {
                    self.sells.retain(|i| *i != id);
                } else {
                    self.sell(id);
                }
            }
            (Thing::Mine(id), Some(Side::Goods | Side::Counter)) => self.sell(id),
            (Thing::Mine(id), Some(Side::Pack)) => self.sells.retain(|i| *i != id),
            (Thing::Line(n), None | Some(Side::Goods | Side::Pack | Side::None)) => {
                self.take_back(Thing::Line(n))
            }
            _ => {}
        }
    }

    fn buy(&mut self, n: usize) {
        if let Some(ware) = self.wares().get(n) {
            self.buys.push(ware.offer.deal);
        }
    }

    fn sell(&mut self, id: ItemId) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        self.put_sell(&game.world, id);
    }

    /// Puts a ware on the counter (for the game, which holds the world).
    pub(crate) fn put_buy(&mut self, deal: Deal) {
        self.buys.push(deal);
    }

    /// Puts something carried on the counter to be sold, if the trader
    /// buys it (for the game, which holds the world).
    pub(crate) fn put_sell(&mut self, world: &World, id: ItemId) {
        let Some(trader) = self.trader else { return };
        self.note.clear();
        match world.bid(trader, id) {
            Some(_) if !self.sells.contains(&id) => self.sells.push(id),
            Some(_) => {}
            None => self.note = refusal(world, trader, id),
        }
    }

    fn take_back(&mut self, thing: Thing) {
        match thing {
            Thing::Ware(n) => {
                if let Some(deal) = self.wares().get(n).map(|w| w.offer.deal) {
                    if let Some(i) = self.buys.iter().rposition(|d| *d == deal) {
                        self.buys.remove(i);
                    }
                }
            }
            Thing::Mine(id) => self.sells.retain(|i| *i != id),
            Thing::Line(n) => {
                let mut kinds: Vec<Deal> = Vec::new();
                for d in &self.buys {
                    if !kinds.contains(d) {
                        kinds.push(*d);
                    }
                }
                if let Some(deal) = kinds.get(n).copied() {
                    if let Some(i) = self.buys.iter().rposition(|d| *d == deal) {
                        self.buys.remove(i);
                    }
                } else if n - kinds.len() < self.sells.len() {
                    self.sells.remove(n - kinds.len());
                }
            }
        }
    }

    /// The words for what is under the pointer.
    fn about(&self, world: &World, wares: &[Ware]) -> String {
        let Some(trader) = self.trader else {
            return String::new();
        };
        match self.thing_at(self.mouse) {
            Some(Thing::Ware(n)) => wares.get(n).map_or(String::new(), |w| {
                let price = w.offer.price.map_or(String::new(), silver);
                let (cw, ch) = w.item.kind.grid_size();
                format!(
                    "{}: {price} silver. It takes {cw} by {ch} cells and weighs {}.",
                    w.offer.label,
                    dungeon_core::stones(w.item.weight())
                )
            }),
            Some(Thing::Mine(id)) => {
                let it = world.item(id);
                match world.bid(trader, id) {
                    Some((price, why)) => format!(
                        "The {}: {} pays {} silver ({why}).",
                        it.display_name(),
                        trader.name(),
                        silver(price)
                    ),
                    None => refusal(world, trader, id),
                }
            }
            Some(Thing::Line(_)) => "A click takes it back off the counter.".to_string(),
            None => String::new(),
        }
    }
}

fn refusal(world: &World, trader: Trader, id: ItemId) -> String {
    let name = world.item(id).display_name();
    match world.bid_refusal(trader, id) {
        Some(why) => format!("{name}  ·  “{why}”"),
        None => format!("The {name}: {} does not buy it.", trader.name()),
    }
}

/// What this visit's Bargain check did to the prices here.
fn bargain_words(world: &World, trader: Trader) -> String {
    match (trader, world.bargain_struck(trader)) {
        (_, None) if !trader.haggles() => "Prices here are not haggled over.".to_string(),
        (_, None) => "Nothing has been haggled over yet this visit.".to_string(),
        (Trader::Collector | Trader::Goldsmith, Some(p)) => {
            dungeon_core::text::text().camp.market[2].replace("{rate}", &p.to_string())
        }
        (Trader::Fence, Some(p)) => {
            format!("Bargain this visit: he pays {p} in the hundred of what a thing is worth.")
        }
        (_, Some(0)) => "Bargain this visit: the prices stand as they are.".to_string(),
        (_, Some(p)) if p < 0 => format!(
            "Bargain this visit: you talked the prices down {} in the hundred. The prices shown have it.",
            -p
        ),
        (_, Some(p)) => format!(
            "Bargain this visit: you pay {p} in the hundred over. The prices shown have it."
        ),
    }
}
