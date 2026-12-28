//! Equipment, belt, carried and open storage, and the ground at the looter's feet.
use dungeon_core::{Action, ContainerId, EquipSlot, ItemDest, ItemId, World};
use godot::classes::{
    CanvasItem, Control, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::art::{Art, Pose};
use crate::front::{rect, Page, FAINT, GOLD, LIGHT, LINE, RAISED, SELECTED};
use crate::game::{dress, Game};
use crate::paint;

const CELL: f32 = 42.;
const BAG_ORIGIN: Vector2 = Vector2::new(292., 86.);
const CHEST_ORIGIN: Vector2 = Vector2::new(612., 86.);
const BELT_ORIGIN: Vector2 = Vector2::new(102., 290.);
const GROUND_Y: f32 = 405.;
const WELL: Color = Color::from_rgba8(17, 26, 26, 255);
const FITS: Color = Color::from_rgba8(133, 209, 137, 255);
const BLOCKED: Color = Color::from_rgba8(244, 117, 87, 255);
pub(crate) const COMMANDS: [(Key, &str); 8] = [
    (Key::SPACE, "Space  Use"),
    (Key::W, "W  Equip"),
    (Key::B, "B  Bag"),
    (Key::D, "D  Drop"),
    (Key::F3, "F3  Tidy"),
    (Key::A, "A  Take all"),
    (Key::N, "N  Next"),
    (Key::ESCAPE, "Close"),
];

pub fn panel_size(storage_width: Option<u32>) -> Vector2 {
    let width = storage_width.map_or(610., |w| CHEST_ORIGIN.x + w.max(5) as f32 * CELL + 24.);
    Vector2::new(width, 530.)
}

fn command_rect(i: usize, width: f32) -> Rect2 {
    let step = (width - 42.) / COMMANDS.len() as f32;
    rect(23. + i as f32 * step, 459., step - 5., 30.)
}

fn ground_rect(i: usize) -> Rect2 {
    rect(104. + i as f32 * CELL, GROUND_Y, CELL, CELL)
}

fn ground_cells(width: f32) -> usize {
    ((width - 126.) / CELL).floor() as usize
}

fn page_button(next: bool) -> Rect2 {
    rect(if next { 61. } else { 24. }, GROUND_Y + 18., 32., 24.)
}

fn at_feet(world: &World) -> &[ItemId] {
    let here = world.player().pos;
    world
        .current_level()
        .cell(here.x, here.y)
        .map_or(&[], |c| &c.items)
}

/// The slots stand round the figure: what is on the head over it, clothes
/// from the outermost in on one side, the rest on the other, the hands below.
fn slot_rect(slot: EquipSlot) -> Rect2 {
    let (column, row) = match slot {
        EquipSlot::Head => return rect(124., 69., CELL, CELL),
        EquipSlot::Over => (0, 0),
        EquipSlot::Body => (0, 1),
        EquipSlot::Under => (0, 2),
        EquipSlot::Arms => (0, 3),
        EquipSlot::MainHand => (0, 4),
        EquipSlot::Bag => (1, 0),
        EquipSlot::Trinket => (1, 1),
        EquipSlot::Legs => (1, 2),
        EquipSlot::Feet => (1, 3),
        EquipSlot::OffHand => (1, 4),
    };
    rect(
        34. + column as f32 * 180.,
        69. + row as f32 * 55.,
        CELL,
        CELL,
    )
}

pub(crate) fn capitalised(mut name: String) -> String {
    if let Some(first) = name.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    name
}

fn well(p: &mut Page, area: Rect2, filled: bool) {
    p.c.draw_rect(area, if filled { RAISED } else { WELL });
    p.c.draw_rect_ex(area.grow(-0.5), LINE)
        .filled(false)
        .width(1.)
        .done();
}

fn icon(p: &mut Page, art: &Art, it: &dungeon_core::Item, area: Rect2) {
    // A multi-cell object has one continuous well, even across seams.
    if area.size.x > CELL || area.size.y > CELL {
        p.c.draw_rect(area.grow(-2.), RAISED);
    }
    draw_item(&mut p.c, art, it, area.grow(-3.));
    if it.count > 1 {
        let n = it.count.to_string();
        let size = Vector2::new(n.len() as f32 * 8. + 6., 15.);
        let badge = Rect2::new(area.end() - size - Vector2::ONE, size);
        p.c.draw_rect(badge, crate::front::PANEL);
        p.center(badge, &n, 11, LIGHT);
    }
    if it.lit {
        p.jewel(area.position + Vector2::new(7., 7.), 4., GOLD);
    }
}

fn item_detail(world: &World, item: ItemId) -> String {
    let it = world.item(item);
    let unnamed = it.gem.is_some() || it.contents().is_some();
    let worth = if unnamed && !it.identified {
        "Unknown value".to_string()
    } else if world.bones_not_sold(item).is_some() {
        "Nobody buys it".to_string()
    } else if it.kind.is_artifact() {
        let words = dungeon_core::artifacts::words();
        words.price[..1].to_uppercase() + &words.price[1..]
    } else {
        let n = it.value();
        if n.is_multiple_of(10) {
            format!("~{} silver", n / 10)
        } else {
            format!("~{}.{} silver", n / 10, n % 10)
        }
    };
    let (w, h) = world.item_size(item);
    let mut parts = vec![
        dungeon_core::stones(world.loaded_weight(item)),
        worth,
        format!("{w} x {h}"),
    ];
    if let Some(weapon) = it.kind.weapon() {
        parts.push(format!(
            "Base damage {}, {}",
            weapon.damage,
            weapon.edge.name()
        ));
        if weapon.light {
            parts.push("Light".into());
        }
        if weapon.two_handed {
            parts.push("Two hands".into());
        }
        if weapon.load > 0 {
            parts.push(
                if it.is_loaded() {
                    "Loaded"
                } else {
                    "Not loaded"
                }
                .into(),
            );
        }
    } else if !it.kind.armour().is_empty() {
        let at: Vec<String> = it
            .kind
            .armour()
            .iter()
            .map(|(at, stops)| format!("{stops} {}", at.name()))
            .collect();
        parts.push(format!("Base armour {}", at.join(", ")));
    } else if it.kind.shield_bonus() > 0 {
        parts.push(format!("Defence +{}", it.kind.shield_bonus()));
    } else if let Some(id) = it.container {
        parts.push(format!("{} inside", world.container(id).items().len()));
    } else if it.kind.stack_limit() > 1 {
        let carried = matches!(it.location, dungeon_core::ItemLocation::Container(c) if world.carried_storages().contains(&c));
        parts.push(format!("{} per stack", world.cell_holds(it.kind, carried)));
    }
    if let Some(state) = it.artifact_state(world.spent_today(item)) {
        parts.push(state[..1].to_uppercase() + &state[1..]);
    }
    if it.eternal() {
        parts.push(dungeon_core::spells::line("ritual_ui_eternal").to_owned());
    } else if it.kind.burn_turns() > 0 {
        parts.push(format!("Fuel {}", it.fuel));
    }
    parts.join("     ")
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

impl Held {
    fn anchor(&self, x: u32, y: u32) -> (u32, u32) {
        (x.saturating_sub(self.grab.0), y.saturating_sub(self.grab.1))
    }

    /// The preview follows the same grabbed cell as the eventual drop.
    fn destination(&self, spot: Spot) -> Option<ItemDest> {
        match spot {
            Spot::Slot(slot) => Some(ItemDest::Equip(slot)),
            Spot::Cell(c, x, y) => Some(ItemDest::Container(c, Some(self.anchor(x, y)))),
            Spot::Outside | Spot::Ground(_) => Some(ItemDest::Ground),
            Spot::Panel => None,
        }
    }
}

/// Hover, Tab and the Bag button all preview the same quick transfer.
/// A pointer over Take all overrides a previously pinned selection.
fn load_for(
    world: &World,
    storage: Option<ContainerId>,
    selected: Option<ItemId>,
    drag: Option<(&Held, Spot)>,
    take_all: bool,
) -> String {
    let preview = if let Some((held, spot)) = drag {
        held.destination(spot)
            .and_then(|dest| world.move_load_note(held.item, dest))
    } else if take_all || selected.is_none() {
        world.pack_all_note(storage)
    } else {
        selected.and_then(|id| {
            let dest = match world.player_bag() {
                Some(c) => ItemDest::Container(c, None),
                None => ItemDest::Equip(EquipSlot::Bag),
            };
            world.move_load_note(id, dest)
        })
    };
    preview.unwrap_or_else(|| world.current_load_note())
}

/// All three lines stay in the card, including a long generated item name.
fn detail_row(p: &Page, x: f32, y: f32, width: f32, text: &str, mut size: i32, color: Color) {
    while size > 12 && p.body.get_string_size_ex(text).font_size(size).done().x > width {
        size -= 1;
    }
    p.c.draw_string_ex(&p.body, Vector2::new(x, y), text)
        .width(width)
        .font_size(size)
        .modulate(color)
        .done();
}

fn grids(
    world: &World,
    storage: Option<ContainerId>,
) -> impl Iterator<Item = (ContainerId, Vector2)> {
    [
        (world.player_bag(), BAG_ORIGIN),
        (storage, CHEST_ORIGIN),
        (Some(world.belt()), BELT_ORIGIN),
    ]
    .into_iter()
    .filter_map(|(id, origin)| Some((id?, origin)))
}

fn grid_rect(world: &World, item: ItemId, x: u32, y: u32, origin: Vector2) -> Rect2 {
    let (w, h) = world.item_size(item);
    Rect2::new(
        origin + Vector2::new(x as f32, y as f32) * CELL,
        Vector2::new(w as f32, h as f32) * CELL,
    )
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct InventoryUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    held: Option<Held>,
    mouse: Vector2,
    /// The item the keys act on when the pointer is on none.
    selected: Option<ItemId>,
    keyboard: bool,
    ground_page: usize,
    pressed_at: Vector2,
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
            keyboard: false,
            ground_page: 0,
            pressed_at: Vector2::ZERO,
        }
    }

    fn draw(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        let world = &game.world;
        let art = &game.art;
        let size = self.base().get_size();
        let storage = game.shown_storage();
        let mut p = Page::overlay(self.to_gd().upcast());
        p.window(Rect2::new(Vector2::ZERO, size));

        let look = crate::figure::of_player(world);
        let face = rect(23., 17., 48., 48.);
        p.c.draw_rect(face, RAISED);
        art.portrait(&mut p.c, &look, face);
        p.outline(face, GOLD);
        p.c.draw_string_ex(&p.body, Vector2::new(84., 35.), &world.player().name)
            .width(182.)
            .font_size(22)
            .modulate(LIGHT)
            .done();
        p.text(
            84.,
            56.,
            &format!("Defence {}", world.defence(false).0),
            14,
            FAINT,
        );
        p.heading(BAG_ORIGIN.x, 40., "Pack", 23);
        let load = world.carried_weight();
        let limit = world.carry_limit();
        let tone = if load > limit { BLOCKED } else { GOLD };
        let weight = format!(
            "{} / {}",
            dungeon_core::stones(load),
            dungeon_core::stones(limit)
        );
        p.text(362., 38., &weight, 14, tone);
        let gauge = rect(BAG_ORIGIN.x, 50., CELL * 7., 6.);
        p.c.draw_rect(gauge, RAISED);
        p.c.draw_rect(
            Rect2::new(
                gauge.position,
                Vector2::new(
                    (gauge.size.x * load as f32 / limit.max(1) as f32).min(gauge.size.x),
                    6.,
                ),
            ),
            tone,
        );
        let caption = if world.player_bag().is_none() {
            "No bag equipped".into()
        } else if load > limit {
            capitalised(world.burden().name().into())
        } else {
            "Carried".into()
        };
        p.text(BAG_ORIGIN.x, 77., &caption, 13, tone);

        // The same equipped layers as the figure on the map.
        let (base, layers) = dress(world);
        let sheets: Vec<_> = std::iter::once(base.as_str())
            .chain(layers.iter().map(String::as_str))
            .collect();
        p.c.draw_set_transform_ex(Vector2::new(81., 120.))
            .scale(Vector2::splat(4.))
            .done();
        art.player_dressed(&mut p.c, Vector2::ZERO, true, 0, &sheets, Pose::Idle);
        p.c.draw_set_transform(Vector2::ZERO);
        p.rule(100., 262., 88.);
        p.center(rect(96., 267., 96., 21.), "Belt   1   2", 12, GOLD);
        let held = self.held.as_ref().map(|h| h.item);
        let spot = self.spot_at(world, storage, self.mouse);
        for slot in EquipSlot::ALL {
            let area = slot_rect(slot);
            let equipped = world.player().equipment[slot.index()];
            well(&mut p, area, equipped.is_some());
            if let Some(item) = equipped.filter(|i| Some(*i) != held) {
                icon(&mut p, art, world.item(item), area);
            }
            if let Some(item) = held {
                let allowed = world.item(item).kind.equip_slots().contains(&slot);
                if allowed || spot == Spot::Slot(slot) {
                    p.outline(area, if allowed { FITS } else { BLOCKED });
                }
            }
            p.center(
                rect(area.position.x - 20., area.end().y, CELL + 40., 13.),
                slot.name(),
                11,
                FAINT,
            );
        }

        let preview = if let (Some(h), Spot::Cell(id, x, y)) = (&self.held, spot) {
            let (w, height) = world.item_size(h.item);
            let (x, y) = h.anchor(x, y);
            let fits = world.can_place_at(h.item, id, x, y);
            Some((
                id,
                Rect2i::new(
                    Vector2i::new(x as i32, y as i32),
                    Vector2i::new(w as i32, height as i32),
                ),
                fits,
            ))
        } else {
            None
        };
        if let Some(id) = storage {
            // Saddlebags are headed by the beast that carries them.
            let place = capitalised(world.storage_name(id).into());
            let (head, under) = match world.bags_of(id) {
                Some(beast) => (world.beast_name(beast).to_string(), place),
                None => (place, "Open".to_string()),
            };
            p.heading(CHEST_ORIGIN.x, 40., &head, 21);
            p.rule(CHEST_ORIGIN.x, 52., size.x - CHEST_ORIGIN.x - 24.);
            p.text(CHEST_ORIGIN.x, 77., &under, 13, GOLD);
        }
        for (id, origin) in grids(world, storage) {
            let cont = world.container(id);
            let mut free = 0;
            for y in 0..cont.height {
                for x in 0..cont.width {
                    let pos = Vector2i::new(x as i32, y as i32);
                    let area = Rect2::new(origin + pos.to_vector2() * CELL, Vector2::splat(CELL));
                    let full = cont.get(x, y).is_some();
                    free += u32::from(!full);
                    well(&mut p, area, full);
                    if let Some((dest, cells, fits)) = preview {
                        if id == dest && cells.contains_point(pos) {
                            p.c.draw_rect(
                                area.grow(-1.),
                                if fits {
                                    Color::from_rgb(0.13, 0.31, 0.20)
                                } else {
                                    SELECTED
                                },
                            );
                            p.outline(area, if fits { FITS } else { BLOCKED });
                        }
                    }
                }
            }
            if id != world.belt() {
                p.text(
                    origin.x + if Some(id) != storage { 170. } else { 96. },
                    77.,
                    &format!("{free} free of {}", cont.width * cont.height),
                    13,
                    FAINT,
                );
            }
            for (item, x, y) in cont.items() {
                if Some(item) != held {
                    icon(
                        &mut p,
                        art,
                        world.item(item),
                        grid_rect(world, item, x, y, origin),
                    );
                }
            }
        }

        let feet = at_feet(world);
        let shown = ground_cells(size.x);
        let page = self.page(world);
        let pages = feet.len().div_ceil(shown).max(1);
        if pages > 1 {
            p.text(
                24.,
                GROUND_Y + 12.,
                &format!("{} / {pages}", page + 1),
                12,
                GOLD,
            );
            for next in [false, true] {
                let area = page_button(next);
                p.button(
                    area,
                    if next { ">" } else { "<" },
                    12,
                    area.contains_point(self.mouse),
                );
            }
        } else {
            p.text(24., GROUND_Y + 16., "Ground", 14, GOLD);
            p.text(
                24.,
                GROUND_Y + 36.,
                &format!("{} here", feet.len()),
                12,
                FAINT,
            );
        }
        for i in 0..shown {
            let area = ground_rect(i);
            let item = feet.get(page * shown + i).copied();
            well(&mut p, area, item.is_some());
            if let Some(item) = item.filter(|id| Some(*id) != held) {
                icon(&mut p, art, world.item(item), area);
            }
        }
        if held.is_some() && matches!(spot, Spot::Ground(_)) {
            p.outline(rect(104., GROUND_Y, CELL * shown as f32, CELL), GOLD);
        }
        let under = self.pointed(world, storage);
        if let Some(area) = under.and_then(|id| self.rect_of(world, storage, id)) {
            p.outline(area, GOLD);
        }

        let words = &dungeon_core::hints::words().pack;
        let info = rect(23., 346., size.x - 46., 51.);
        p.c.draw_rect(info, WELL);
        let line = self.load_line(world, storage);
        if let Some(item) = held.or(under) {
            let it = world.item(item);
            icon(&mut p, art, it, rect(32., 348., 32., 32.));
            let width = info.end().x - 81.;
            detail_row(
                &p,
                72.,
                361.,
                width,
                &capitalised(it.display_name()),
                17,
                LIGHT,
            );
            detail_row(&p, 72., 377., width, &item_detail(world, item), 15, FAINT);
        } else {
            detail_row(&p, 35., 361., info.size.x - 24., &words.choose, 17, LIGHT);
            detail_row(&p, 35., 377., info.size.x - 24., &words.drag, 15, FAINT);
        }
        detail_row(&p, 35., 392., info.size.x - 24., &line, 15, GOLD);

        for (i, &(_, label)) in COMMANDS.iter().enumerate() {
            let area = command_rect(i, size.x);
            p.button(area, label, 11, area.contains_point(self.mouse));
        }
        let hint = if let Some(held) = &self.held {
            match (spot, preview) {
                (Spot::Outside | Spot::Ground(_), _) => &words.drop_here,
                (Spot::Slot(slot), _)
                    if !world.item(held.item).kind.equip_slots().contains(&slot) =>
                {
                    &words.blocked
                }
                (_, Some((_, _, false))) => &words.blocked,
                (Spot::Panel, _) => &words.drag,
                _ => &words.place,
            }
        } else if storage.is_some() {
            &words.transfer
        } else {
            &words.ready
        };
        p.center(rect(20., 493., size.x - 40., 22.), hint, 12, FAINT);
        if let Some(h) = &self.held {
            let it = world.item(h.item);
            let (w, hh) = world.item_size(h.item);
            let size = Vector2::new(w as f32, hh as f32) * CELL;
            let corner = self.mouse
                - (Vector2::new(h.grab.0 as f32, h.grab.1 as f32) + Vector2::splat(0.5)) * CELL;
            draw_item(&mut p.c, art, it, Rect2::new(corner, size));
        } else if let Some(id) = under {
            if let Some(area) = self.rect_of(world, storage, id) {
                let corner = self.base().get_position();
                crate::craft_ui::card(&mut p, world.item(id), area, corner);
            }
        }
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.mouse = motion.get_position();
            if self.held.is_none() {
                self.keyboard = false;
            }
            self.base_mut().queue_redraw();
            return;
        }
        let Ok(button) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        self.mouse = button.get_position();
        let pressed = button.is_pressed();
        let which = button.get_button_index();
        self.base_mut().accept_event();
        if !pressed {
            if which == MouseButton::LEFT {
                self.put_down();
            }
            return;
        }
        let Some(mut game) = self.game.clone() else {
            return;
        };
        // The list of conditions lies over the pack and takes its clicks.
        if game.bind().states_open() {
            let point = self.base().get_position() + self.mouse;
            game.call_deferred(
                "states_click",
                &[which.ord().to_variant(), point.to_variant()],
            );
            return;
        }
        let width = self.base().get_size().x;
        if self.held.is_some() {
            if which == MouseButton::RIGHT {
                self.turn_held();
            }
            return;
        }
        if which == MouseButton::LEFT {
            if let Some(i) =
                (0..COMMANDS.len()).find(|&i| command_rect(i, width).contains_point(self.mouse))
            {
                game.call_deferred("pack_button", &[COMMANDS[i].0.ord().to_variant()]);
                return;
            }
        }
        let game = game.bind();
        let world = &game.world;
        let pages = at_feet(world).len().div_ceil(ground_cells(width));
        if pages > 1 {
            for next in [false, true] {
                let wheel = if next {
                    MouseButton::WHEEL_DOWN
                } else {
                    MouseButton::WHEEL_UP
                };
                if (which == MouseButton::LEFT && page_button(next).contains_point(self.mouse))
                    || which == wheel
                {
                    self.ground_page =
                        (self.page(world) + if next { 1 } else { pages - 1 }) % pages;
                    self.selected = None;
                    self.keyboard = false;
                    self.base_mut().queue_redraw();
                    return;
                }
            }
        }
        let under = self.under_mouse(world, game.shown_storage());
        drop(game);
        self.selected = under;
        self.keyboard = false;
        match which {
            MouseButton::RIGHT if under.is_some() => {
                let at = self.base().get_position() + self.mouse;
                if let Some(mut game) = self.game.clone() {
                    game.call_deferred("pack_menu", &[at.to_variant()]);
                }
            }
            MouseButton::LEFT if button.is_shift_pressed() => self.split_under(),
            MouseButton::LEFT if button.is_double_click() && under.is_some() => {
                if let Some(mut game) = self.game.clone() {
                    game.call_deferred("pack_button", &[Key::ENTER.ord().to_variant()]);
                }
            }
            MouseButton::LEFT => self.pick_up(),
            _ => {}
        }
        self.base_mut().queue_redraw();
    }
}

impl InventoryUi {
    pub(crate) fn load_line(&self, world: &World, storage: Option<ContainerId>) -> String {
        let take_all = COMMANDS.iter().enumerate().any(|(i, (key, _))| {
            *key == Key::A && command_rect(i, self.base().get_size().x).contains_point(self.mouse)
        });
        load_for(
            world,
            storage,
            self.pointed(world, storage),
            self.held
                .as_ref()
                .map(|held| (held, self.spot_at(world, storage, self.mouse))),
            take_all && !self.keyboard,
        )
    }

    pub(crate) fn reset(&mut self) {
        self.held = None;
        self.selected = None;
        self.keyboard = false;
        self.mouse = Vector2::ZERO;
        self.ground_page = 0;
    }

    pub(crate) fn dragging(&self) -> bool {
        self.held.is_some()
    }

    pub(crate) fn cancel_drag(&mut self) -> bool {
        let cancelled = self.held.take().is_some();
        if cancelled {
            self.base_mut().queue_redraw();
        }
        cancelled
    }

    fn page(&self, world: &World) -> usize {
        let last = at_feet(world).len().saturating_sub(1) / ground_cells(self.base().get_size().x);
        self.ground_page.min(last)
    }

    pub(crate) fn select(&mut self, world: &World, item: Option<ItemId>) {
        self.selected = item;
        self.keyboard = true;
        if let Some(i) = item.and_then(|id| at_feet(world).iter().position(|&i| i == id)) {
            self.ground_page = i / ground_cells(self.base().get_size().x);
        }
        self.base_mut().queue_redraw();
    }

    fn spot_at(&self, world: &World, storage: Option<ContainerId>, p: Vector2) -> Spot {
        if !Rect2::new(Vector2::ZERO, self.base().get_size()).contains_point(p) {
            return Spot::Outside;
        }
        for slot in EquipSlot::ALL {
            if slot_rect(slot).contains_point(p) {
                return Spot::Slot(slot);
            }
        }
        for (id, origin) in grids(world, storage) {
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
        let shown = ground_cells(self.base().get_size().x);
        for i in 0..shown {
            if ground_rect(i).contains_point(p) {
                return Spot::Ground(self.page(world) * shown + i);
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

    fn under_mouse(&self, world: &World, storage: Option<ContainerId>) -> Option<ItemId> {
        match self.spot_at(world, storage, self.mouse) {
            Spot::Slot(slot) => world.player().equipment[slot.index()],
            Spot::Cell(id, x, y) => world.container(id).get(x, y),
            Spot::Ground(i) => at_feet(world).get(i).copied(),
            _ => None,
        }
    }

    /// Tab owns focus until the mouse actually moves. A mouse click pins
    /// the item so a button can act on it when the pointer leaves the grid.
    pub(crate) fn pointed(&self, world: &World, storage: Option<ContainerId>) -> Option<ItemId> {
        if !self.keyboard {
            if let Some(item) = self.under_mouse(world, storage) {
                return Some(item);
            }
        }
        self.selected
            .filter(|i| Self::items_in_order(world, storage).contains(i))
    }

    /// Where an item is drawn on the panel, if it is.
    fn rect_of(&self, world: &World, storage: Option<ContainerId>, item: ItemId) -> Option<Rect2> {
        for slot in EquipSlot::ALL {
            if world.player().equipment[slot.index()] == Some(item) {
                return Some(slot_rect(slot));
            }
        }
        for (id, origin) in grids(world, storage) {
            if let Some((_, x, y)) = world
                .container(id)
                .items()
                .into_iter()
                .find(|(i, _, _)| *i == item)
            {
                return Some(grid_rect(world, item, x, y, origin));
            }
        }
        let count = ground_cells(self.base().get_size().x);
        at_feet(world)
            .iter()
            .skip(self.page(world) * count)
            .take(count)
            .position(|i| *i == item)
            .map(ground_rect)
    }

    /// Where the menu of the chosen item opens for the keyboard: at the
    /// item's own corner.
    pub(crate) fn menu_corner(&self, world: &World, storage: Option<ContainerId>) -> Vector2 {
        let area = self
            .pointed(world, storage)
            .and_then(|id| self.rect_of(world, storage, id));
        self.base().get_position() + area.map_or(self.mouse, |r| r.position + r.size * 0.75)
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
        self.pressed_at = self.mouse;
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
        self.base_mut().queue_redraw();
        if self.mouse.distance_to(self.pressed_at) < 3. {
            return;
        }
        let Some(mut game) = self.game.clone() else {
            return;
        };
        let mut game = game.bind_mut();
        let storage = game.shown_storage();
        let spot = self.spot_at(&game.world, storage, self.mouse);
        if let Some(dest) = held.destination(spot) {
            game.act(Action::MoveItem(held.item, dest));
        }
        game.refresh_ui();
    }
}

/// Draws an item into its cells, turned on its side if it lies that way.
pub(crate) fn draw_item(c: &mut Gd<CanvasItem>, art: &Art, it: &dungeon_core::Item, rect: Rect2) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon_core::{Background, ItemKind, ItemLocation};

    #[test]
    fn the_pack_previews_the_pointed_item_or_the_entire_pile_and_updates_after_taking() {
        let b = Background::Thief;
        let mut w = World::new_practice(9, "Ada", b.character(), Some(b));
        let floor = ItemLocation::Ground(w.player().pos);
        let id = w.spawn_item(ItemKind::Axe, floor).unwrap();
        w.spawn_item(ItemKind::Axe, floor).unwrap();
        let one = load_for(&w, None, Some(id), None, false);
        assert!(one.starts_with("In bag ") && one.contains("stone bridge"));
        let all = load_for(&w, None, Some(id), None, true);
        assert_eq!(all, load_for(&w, None, None, None, false));
        assert_ne!(all, one.replace("In bag", "Take all"));
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(id, ItemDest::Container(bag, None)));
        assert_eq!(
            one.replace("In bag", "Now"),
            load_for(&w, None, Some(id), None, false)
        );
        let held = Held {
            item: id,
            grab: (0, 1),
        };
        assert_eq!(
            held.destination(Spot::Cell(bag, 2, 4)),
            Some(ItemDest::Container(bag, Some((2, 3))))
        );
        let drop = load_for(&w, None, Some(id), Some((&held, Spot::Outside)), false);
        w.perform(Action::MoveItem(id, ItemDest::Ground));
        assert_eq!(drop.replace("If dropped", "Now"), w.current_load_note());
    }
}
