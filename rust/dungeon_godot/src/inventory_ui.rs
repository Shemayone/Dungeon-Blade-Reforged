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

pub fn panel_size(storage_open: bool) -> Vector2 {
    let width = if storage_open {
        CHEST_ORIGIN.x + CHEST_AREA_WIDTH + PAD
    } else {
        CHEST_ORIGIN.x
    };
    Vector2::new(width, PAD + HEADER + 4.0 * SLOT_BLOCK.y + FOOTER + PAD)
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
}

#[godot_api]
impl IControl for InventoryUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            held: None,
            mouse: Vector2::ZERO,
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
            let (w, hh) = world.item(h.item).kind.grid_size();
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
        for (id, origin, title) in grids {
            let mut title = title.to_string();
            if let Some(first) = title.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            text(&mut c, Vector2::new(origin.x, PAD + 14.0), &title, 16);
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
                let (w, h) = kind.grid_size();
                let rect = Rect2::new(
                    origin + Vector2::new(x as f32, y as f32) * CELL + Vector2::splat(2.0),
                    Vector2::new(w as f32, h as f32) * CELL - Vector2::splat(4.0),
                );
                if !art.inventory_item(&mut c, it, rect) {
                    c.draw_rect(rect, Color::from_rgba8(84, 74, 66, 255));
                    paint::item(&mut c, kind, rect.position, rect.size);
                }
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
        let foot = size.y - PAD - FOOTER + 16.0;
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
        text(&mut c, Vector2::new(PAD, foot), &load, 13);
        let under = match self.spot_at(world, storage, self.mouse) {
            Spot::Slot(slot) => world.player().equipment[slot.index()],
            Spot::Cell(id, x, y) => world.container(id).get(x, y),
            _ => None,
        };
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
            text(&mut c, Vector2::new(PAD, foot + 18.0), &line, 13);
        }

        if let Some(h) = &self.held {
            let it = world.item(h.item);
            let kind = it.kind;
            let (w, hh) = kind.grid_size();
            let size = Vector2::new(w as f32, hh as f32) * CELL;
            let corner = self.mouse
                - (Vector2::new(h.grab.0 as f32, h.grab.1 as f32) + Vector2::splat(0.5)) * CELL;
            if !art.inventory_item(&mut c, it, Rect2::new(corner, size)) {
                c.draw_rect(
                    Rect2::new(corner, size),
                    Color::from_rgba8(120, 104, 80, 150),
                );
                paint::item(&mut c, kind, corner, size);
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.mouse = motion.get_position();
            // The line at the foot follows the pointer.
            self.base_mut().queue_redraw();
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if button.get_button_index() != MouseButton::LEFT {
                return;
            }
            self.mouse = button.get_position();
            if button.is_pressed() {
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
        let grids = [(world.player_bag(), BAG_ORIGIN), (storage, CHEST_ORIGIN)];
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
        Spot::Panel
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
            Spot::Outside => Some(ItemDest::Ground),
            Spot::Panel => None,
        };
        if let Some(dest) = dest {
            game.act(Action::MoveItem(held.item, dest));
        }
        game.refresh_ui();
    }
}
