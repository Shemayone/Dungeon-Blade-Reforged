//! Inventory window: equipment slots, the bag's grid and, when a chest is
//! open, its grid. Items are moved between them, or onto the ground, by
//! drag and drop.

use dungeon_core::{Action, ContainerId, EquipSlot, ItemDest, ItemId, World};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::art::{Art, CellLook};
use crate::game::Game;
use crate::paint;

const CELL: f32 = 40.0;
const PAD: f32 = 16.0;
const HEADER: f32 = 28.0;
/// Room under the grids for the load and what the pointer is on.
const FOOTER: f32 = 40.0;
const SLOT_BLOCK: Vector2 = Vector2::new(92.0, 62.0);
const EQUIP_ORIGIN: Vector2 = Vector2::new(PAD, PAD + HEADER);
const BAG_ORIGIN: Vector2 = Vector2::new(PAD + 2.0 * 92.0 + PAD, PAD + HEADER);
const BAG_AREA_WIDTH: f32 = 7.0 * CELL;
const CHEST_ORIGIN: Vector2 =
    Vector2::new(PAD + 2.0 * 92.0 + PAD + BAG_AREA_WIDTH + PAD, PAD + HEADER);
const CHEST_AREA_WIDTH: f32 = 8.0 * CELL;
/// The two belt cells sit under the equipment.
const BELT_ORIGIN: Vector2 = Vector2::new(PAD + 52.0, PAD + HEADER + 4.0 * 62.0);
/// Where the lines about the load and the item under the pointer start.
const NOTES_X: f32 = PAD + 2.0 * 92.0 + PAD;
/// The strip under everything for what lies at the looter's feet.
const GROUND_TOP: f32 = PAD + HEADER + 4.0 * SLOT_BLOCK.y + FOOTER;
const GROUND_H: f32 = 62.0;

pub fn panel_size(storage_open: bool) -> Vector2 {
    let width = if storage_open {
        CHEST_ORIGIN.x + CHEST_AREA_WIDTH + PAD
    } else {
        CHEST_ORIGIN.x
    };
    Vector2::new(width, GROUND_TOP + GROUND_H + PAD)
}

/// The cell of the strip that shows what lies at the looter's feet.
fn ground_rect(i: usize) -> Rect2 {
    Rect2::new(
        Vector2::new(PAD + i as f32 * CELL, GROUND_TOP + 20.0),
        Vector2::splat(CELL),
    )
}

/// How many things at the looter's feet the strip can show.
fn ground_cells(width: f32) -> usize {
    ((width - 2.0 * PAD) / CELL).floor().max(0.0) as usize
}

/// What lies on the looter's own tile.
fn at_feet(world: &World) -> Vec<ItemId> {
    let here = world.player().pos;
    world
        .current_level()
        .cell(here.x, here.y)
        .map(|c| c.items.clone())
        .unwrap_or_default()
}

fn slot_rect(slot: EquipSlot) -> Rect2 {
    let i = slot.index();
    let corner =
        EQUIP_ORIGIN + Vector2::new((i % 2) as f32 * SLOT_BLOCK.x, (i / 2) as f32 * SLOT_BLOCK.y);
    Rect2::new(
        corner + Vector2::new((SLOT_BLOCK.x - CELL) / 2.0, 0.0),
        Vector2::splat(CELL),
    )
}

/// What is under a point of the panel.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Spot {
    Slot(EquipSlot),
    Cell(ContainerId, u32, u32),
    /// A place in the strip of what lies at the looter's feet.
    Ground(usize),
    Panel,
    Outside,
}

struct Held {
    item: ItemId,
    /// Which cell of the item was grabbed, so it lands where it is shown.
    grab: (u32, u32),
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct InventoryUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    held: Option<Held>,
    mouse: Vector2,
    /// The item the keys act on when the pointer is on none.
    pub(crate) selected: Option<ItemId>,
}

#[godot_api]
impl IControl for InventoryUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            held: None,
            mouse: Vector2::ZERO,
            selected: None,
        }
    }

    fn draw(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        let world = &game.world;
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at, s)
                    .font_size(size)
                    .modulate(Color::from_rgba8(226, 220, 204, 255))
                    .done();
            }
        };

        let size = self.base().get_size();
        c.draw_rect(
            Rect2::new(Vector2::ZERO, size),
            Color::from_rgba8(73, 44, 44, 245),
        );
        c.draw_rect_ex(
            Rect2::new(Vector2::ZERO, size),
            Color::from_rgba8(206, 170, 90, 255),
        )
        .filled(false)
        .width(2.0)
        .done();
        text(&mut c, Vector2::new(PAD, PAD + 14.0), "Equipment", 16);

        let slot_bg = Color::from_rgba8(58, 52, 48, 255);
        let line = Color::from_rgba8(110, 100, 90, 255);
        let held = self.held.as_ref().map(|h| h.item);
        let art = &game.art;
        let storage = game.shown_storage();

        for slot in EquipSlot::ALL {
            let rect = slot_rect(slot);
            let drawn = art.slot(&mut c, slot, rect);
            if !drawn {
                c.draw_rect(rect, slot_bg);
                c.draw_rect_ex(rect, line).filled(false).width(1.0).done();
            }
            if !drawn || !Art::slot_has_label(slot) {
                text(
                    &mut c,
                    Vector2::new(rect.position.x - 20.0, rect.position.y + CELL + 14.0),
                    slot.name(),
                    12,
                );
            }
            if let Some(item) = world.player().equipment[slot.index()].filter(|i| Some(*i) != held)
            {
                let it = world.item(item);
                let kind = it.kind;
                let inner = Rect2::new(
                    rect.position + Vector2::splat(4.0),
                    rect.size - Vector2::splat(8.0),
                );
                // The slot's own word is covered while something is in it.
                c.draw_rect(inner, slot_bg);
                if !art.inventory_item(&mut c, it, inner) {
                    paint::item(&mut c, kind, inner.position, inner.size);
                }
            }
        }

        // Where the held item would land, to tint those cells.
        let mut preview: Option<(ContainerId, Rect2i, bool)> = None;
        if let (Some(h), Spot::Cell(id, x, y)) =
            (&self.held, self.spot_at(world, storage, self.mouse))
        {
            let (w, hh) = world.item_size(h.item);
            let (x, y) = (x.saturating_sub(h.grab.0), y.saturating_sub(h.grab.1));
            // Onto its like it pours in; elsewhere it needs the room.
            let pours = world
                .container(id)
                .get(x, y)
                .is_some_and(|o| world.stacks_with(h.item, o));
            let fits = pours || world.container(id).fits_at_ignoring(x, y, w, hh, h.item);
            let cells = Rect2i::new(
                Vector2i::new(x as i32, y as i32),
                Vector2i::new(w as i32, hh as i32),
            );
            preview = Some((id, cells, fits));
        }

        let mut grids = Vec::new();
        if let Some(bag) = world.player_bag() {
            grids.push((bag, BAG_ORIGIN, "Bag"));
        } else {
            text(
                &mut c,
                Vector2::new(BAG_ORIGIN.x, PAD + 14.0),
                "No bag equipped",
                16,
            );
        }
        if let Some(storage) = storage {
            grids.push((storage, CHEST_ORIGIN, world.storage_name(storage)));
        }
        grids.push((world.belt(), BELT_ORIGIN, ""));
        text(&mut c, Vector2::new(PAD, BELT_ORIGIN.y + 25.0), "Belt", 13);
        for (id, origin, title) in grids {
            let mut title = title.to_string();
            if let Some(first) = title.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            let belt = id == world.belt();
            if !belt {
                text(&mut c, Vector2::new(origin.x, PAD + 14.0), &title, 16);
            }
            let cont = world.container(id);
            for y in 0..cont.height {
                for x in 0..cont.width {
                    let rect = Rect2::new(
                        origin + Vector2::new(x as f32, y as f32) * CELL,
                        Vector2::splat(CELL),
                    );
                    let look = match preview {
                        Some((pid, cells, fits))
                            if pid == id
                                && cells.contains_point(Vector2i::new(x as i32, y as i32)) =>
                        {
                            if fits {
                                CellLook::Fits
                            } else {
                                CellLook::Blocked
                            }
                        }
                        _ => CellLook::Plain,
                    };
                    if belt && look == CellLook::Plain && art.belt_cell(&mut c, rect) {
                        continue;
                    }
                    if !art.grid_cell(&mut c, look, rect) {
                        c.draw_rect(rect, slot_bg);
                        c.draw_rect_ex(rect, line).filled(false).width(1.0).done();
                    }
                }
            }
            for (item, x, y) in cont.items() {
                if Some(item) == held {
                    continue;
                }
                let it = world.item(item);
                let kind = it.kind;
                let (w, h) = world.item_size(item);
                let rect = Rect2::new(
                    origin + Vector2::new(x as f32, y as f32) * CELL + Vector2::splat(2.0),
                    Vector2::new(w as f32, h as f32) * CELL - Vector2::splat(4.0),
                );
                draw_item(&mut c, art, it, rect);
                // How many, for what comes by the handful.
                if kind.stack_limit() > 1 {
                    text(
                        &mut c,
                        rect.position + Vector2::new(2.0, rect.size.y - 3.0),
                        &it.count.to_string(),
                        11,
                    );
                }
            }
        }

        // The load, and what the pointer rests on.
        let foot = GROUND_TOP - FOOTER + 16.0;
        let burden = world.burden();
        let load = format!(
            "Load: {} of {}{}",
            dungeon_core::stones(world.carried_weight()),
            dungeon_core::stones(world.carry_limit()),
            if burden == dungeon_core::Burden::Unburdened {
                String::new()
            } else {
                format!(" ({})", burden.name())
            }
        );
        text(&mut c, Vector2::new(NOTES_X, foot), &load, 13);
        // What lies at the looter's feet, to take up or to wear from
        // where it lies.
        let feet = at_feet(world);
        text(
            &mut c,
            Vector2::new(PAD, GROUND_TOP + 14.0),
            "At your feet    Tab: next thing   W: wear or wield   B: into the bag   D: drop   A: take all",
            12,
        );
        let shown = ground_cells(size.x);
        for i in 0..shown {
            let rect = ground_rect(i);
            if !art.grid_cell(&mut c, CellLook::Plain, rect) {
                c.draw_rect(rect, slot_bg);
                c.draw_rect_ex(rect, line).filled(false).width(1.0).done();
            }
            let Some(&item) = feet.get(i).filter(|i| Some(**i) != held) else {
                continue;
            };
            let it = world.item(item);
            let inner = Rect2::new(
                rect.position + Vector2::splat(4.0),
                rect.size - Vector2::splat(8.0),
            );
            if !art.inventory_item(&mut c, it, inner) {
                paint::item(&mut c, it.kind, inner.position, inner.size);
            }
            if it.kind.stack_limit() > 1 {
                text(
                    &mut c,
                    rect.position + Vector2::new(2.0, rect.size.y - 3.0),
                    &it.count.to_string(),
                    11,
                );
            }
        }
        if feet.len() > shown {
            text(
                &mut c,
                Vector2::new(size.x - PAD - 30.0, GROUND_TOP + 14.0),
                &format!("+{}", feet.len() - shown),
                12,
            );
        }
        // The thing the keys act on.
        let under = self.pointed(world, storage);
        if let Some(rect) = under.and_then(|i| self.rect_of(world, storage, i)) {
            c.draw_rect_ex(rect, Color::from_rgba8(236, 200, 110, 255))
                .filled(false)
                .width(2.0)
                .done();
        }
        if let Some(item) = self.held.as_ref().map(|h| h.item).or(under) {
            let it = world.item(item);
            let worth = if it.gem.is_some() && !it.identified {
                "worth unknown until it is named".to_string()
            } else {
                let tenths = it.value();
                if tenths % 10 == 0 {
                    format!("worth about {} silver", tenths / 10)
                } else {
                    format!("worth about {}.{} silver", tenths / 10, tenths % 10)
                }
            };
            let mut name = it.display_name();
            if let Some(first) = name.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            let line = format!(
                "{name}: {}, {worth}",
                dungeon_core::stones(world.loaded_weight(item))
            );
            text(&mut c, Vector2::new(NOTES_X, foot + 18.0), &line, 13);
        }

        if let Some(h) = &self.held {
            let it = world.item(h.item);
            let (w, hh) = world.item_size(h.item);
            let size = Vector2::new(w as f32, hh as f32) * CELL;
            let corner = self.mouse
                - (Vector2::new(h.grab.0 as f32, h.grab.1 as f32) + Vector2::splat(0.5)) * CELL;
            draw_item(&mut c, art, it, Rect2::new(corner, size));
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.mouse = motion.get_position();
            // The line at the foot follows the pointer.
            self.base_mut().queue_redraw();
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            self.mouse = button.get_position();
            // A right click turns what is held on its side.
            if button.get_button_index() == MouseButton::RIGHT {
                if button.is_pressed() {
                    self.turn_held();
                    self.base_mut().accept_event();
                }
                return;
            }
            if button.get_button_index() != MouseButton::LEFT {
                return;
            }
            if button.is_pressed() && button.is_shift_pressed() {
                self.split_under();
            } else if button.is_pressed() {
                self.pick_up();
            } else {
                self.put_down();
            }
            self.base_mut().accept_event();
        }
    }
}

impl InventoryUi {
    fn spot_at(&self, world: &World, storage: Option<ContainerId>, p: Vector2) -> Spot {
        if !Rect2::new(Vector2::ZERO, self.base().get_size()).contains_point(p) {
            return Spot::Outside;
        }
        for slot in EquipSlot::ALL {
            if slot_rect(slot).contains_point(p) {
                return Spot::Slot(slot);
            }
        }
        let grids = [
            (world.player_bag(), BAG_ORIGIN),
            (storage, CHEST_ORIGIN),
            (Some(world.belt()), BELT_ORIGIN),
        ];
        for (id, origin) in grids {
            let Some(id) = id else { continue };
            let cont = world.container(id);
            let rel = (p - origin) / CELL;
            if rel.x >= 0.0
                && rel.y >= 0.0
                && (rel.x as u32) < cont.width
                && (rel.y as u32) < cont.height
            {
                return Spot::Cell(id, rel.x as u32, rel.y as u32);
            }
        }
        let feet = at_feet(world)
            .len()
            .min(ground_cells(self.base().get_size().x));
        // One place past the last thing, so there is somewhere to drop.
        for i in 0..=feet {
            if ground_rect(i).contains_point(p) {
                return Spot::Ground(i);
            }
        }
        Spot::Panel
    }

    /// Everything the pack screen shows, in the order Tab goes round it:
    /// worn and held, bag, belt, what stands open, what lies underfoot.
    pub(crate) fn items_in_order(world: &World, storage: Option<ContainerId>) -> Vec<ItemId> {
        let mut out: Vec<ItemId> = EquipSlot::ALL
            .into_iter()
            .filter_map(|s| world.player().equipment[s.index()])
            .collect();
        for id in [world.player_bag(), Some(world.belt()), storage]
            .into_iter()
            .flatten()
        {
            out.extend(world.container(id).items().into_iter().map(|(i, _, _)| i));
        }
        out.extend(at_feet(world));
        out
    }

    /// The item under the pointer, or else the one chosen with Tab.
    pub(crate) fn pointed(&self, world: &World, storage: Option<ContainerId>) -> Option<ItemId> {
        let under = match self.spot_at(world, storage, self.mouse) {
            Spot::Slot(slot) => world.player().equipment[slot.index()],
            Spot::Cell(id, x, y) => world.container(id).get(x, y),
            Spot::Ground(i) => at_feet(world).get(i).copied(),
            _ => None,
        };
        under.or(self
            .selected
            .filter(|i| Self::items_in_order(world, storage).contains(i)))
    }

    /// Where an item is drawn on the panel, if it is.
    fn rect_of(&self, world: &World, storage: Option<ContainerId>, item: ItemId) -> Option<Rect2> {
        for slot in EquipSlot::ALL {
            if world.player().equipment[slot.index()] == Some(item) {
                return Some(slot_rect(slot));
            }
        }
        let grids = [
            (world.player_bag(), BAG_ORIGIN),
            (storage, CHEST_ORIGIN),
            (Some(world.belt()), BELT_ORIGIN),
        ];
        for (id, origin) in grids {
            let Some(id) = id else { continue };
            if let Some((_, x, y)) = world
                .container(id)
                .items()
                .into_iter()
                .find(|(i, _, _)| *i == item)
            {
                let (w, h) = world.item_size(item);
                return Some(Rect2::new(
                    origin + Vector2::new(x as f32, y as f32) * CELL,
                    Vector2::new(w as f32, h as f32) * CELL,
                ));
            }
        }
        at_feet(world)
            .iter()
            .position(|i| *i == item)
            .filter(|i| *i < ground_cells(self.base().get_size().x))
            .map(ground_rect)
    }

    /// Turns the held item on its side, so it can be laid across.
    fn turn_held(&mut self) {
        let Some(item) = self.held.as_ref().map(|h| h.item) else {
            return;
        };
        if let Some(mut game) = self.game.clone() {
            game.bind_mut().act(Action::Rotate(item));
        }
        if let Some(held) = &mut self.held {
            held.grab = (0, 0);
        }
        self.base_mut().queue_redraw();
    }

    /// Shift and a click halves the stack under the pointer.
    fn split_under(&mut self) {
        let Some(mut game) = self.game.clone() else {
            return;
        };
        let mut game = game.bind_mut();
        let storage = game.shown_storage();
        if let Spot::Cell(c, x, y) = self.spot_at(&game.world, storage, self.mouse) {
            if let Some(item) = game.world.container(c).get(x, y) {
                game.act(Action::Split(item));
            }
        }
        game.refresh_ui();
    }

    fn pick_up(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        let world = &game.world;
        let storage = game.shown_storage();
        self.held = match self.spot_at(world, storage, self.mouse) {
            Spot::Slot(slot) => {
                world.player().equipment[slot.index()].map(|item| Held { item, grab: (0, 0) })
            }
            Spot::Cell(c, x, y) => world.container(c).get(x, y).map(|item| {
                let origin = world
                    .container(c)
                    .items()
                    .into_iter()
                    .find(|(i, _, _)| *i == item);
                let (ox, oy) = origin.map(|(_, ox, oy)| (ox, oy)).unwrap_or((x, y));
                Held {
                    item,
                    grab: (x - ox, y - oy),
                }
            }),
            Spot::Ground(i) => at_feet(world)
                .get(i)
                .map(|&item| Held { item, grab: (0, 0) }),
            Spot::Panel | Spot::Outside => None,
        };
        drop(game);
        self.base_mut().queue_redraw();
    }

    fn put_down(&mut self) {
        let Some(held) = self.held.take() else { return };
        let Some(mut game) = self.game.clone() else {
            return;
        };
        let mut game = game.bind_mut();
        let storage = game.shown_storage();
        let spot = self.spot_at(&game.world, storage, self.mouse);
        let dest = match spot {
            Spot::Slot(slot) => Some(ItemDest::Equip(slot)),
            Spot::Cell(c, x, y) => {
                let at = (x.saturating_sub(held.grab.0), y.saturating_sub(held.grab.1));
                Some(ItemDest::Container(c, Some(at)))
            }
            Spot::Outside | Spot::Ground(_) => Some(ItemDest::Ground),
            Spot::Panel => None,
        };
        if let Some(dest) = dest {
            game.act(Action::MoveItem(held.item, dest));
        }
        game.refresh_ui();
    }
}

/// Draws an item into its cells, turned on its side if it lies that way.
fn draw_item(c: &mut Gd<CanvasItem>, art: &Art, it: &dungeon_core::Item, rect: Rect2) {
    if !it.rotated {
        if !art.inventory_item(c, it, rect) {
            c.draw_rect(rect, Color::from_rgba8(84, 74, 66, 255));
            paint::item(c, it.kind, rect.position, rect.size);
        }
        return;
    }
    // A quarter turn about the top right corner maps the upright
    // picture onto the cells it takes lying down.
    let upright = Rect2::new(Vector2::ZERO, Vector2::new(rect.size.y, rect.size.x));
    c.draw_set_transform_ex(rect.position + Vector2::new(rect.size.x, 0.0))
        .rotation(std::f32::consts::FRAC_PI_2)
        .done();
    if !art.inventory_item(c, it, upright) {
        c.draw_rect(upright, Color::from_rgba8(84, 74, 66, 255));
        paint::item(c, it.kind, upright.position, upright.size);
    }
    c.draw_set_transform(Vector2::ZERO);
}
