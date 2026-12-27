//! What lies over the map while playing: the status strip of bars, the
//! hand bar with the belt's keys, the minimap in the corner, and dread
//! closing in at the edges of the screen.

use dungeon_core::wound::{Location, Severity};
use dungeon_core::{EquipSlot, World};
use godot::classes::{CanvasItem, Control, IControl};
use godot::prelude::*;

use crate::front;
use crate::game::Game;

/// The strip of bars, under the status lines.
const STRIP: Vector2 = Vector2::new(6.0, 62.0);
const BAR_W: f32 = 138.0;
const BAR_H: f32 = 5.0;
/// The bar of the work in hand, under the strip.
pub(crate) const WORK_W: f32 = 420.0;
/// The minimap's box in the top right corner.
pub(crate) const MINI: Rect2 = front::rect(1280.0 - 6.0 - 232.0, 4.0, 232.0, 160.0);
/// The first field's way back to the country, directly under the minimap.
pub(crate) const COUNTRY_BUTTON: Rect2 = front::rect(
    MINI.position.x,
    MINI.position.y + MINI.size.y + 6.0,
    MINI.size.x,
    34.0,
);
/// Pixels a cell takes on the minimap.
const MINI_CELL: f32 = 4.0;
/// The hand bar, over the log at the right.
const HAND_CELL: f32 = 44.0;
const HAND_ORIGIN: Vector2 = Vector2::new(1280.0 - 6.0 - 4.0 * 52.0, 720.0 - 236.0 - 70.0);

/// The card of the marked target, under the minimap.
const TARGET_W: f32 = 270.0;
const TARGET_H: f32 = 76.0;

const STAMINA: Color = Color::from_rgba8(96, 170, 86, 255);
const DREAD: Color = Color::from_rgba8(150, 92, 170, 255);
const FLAME: Color = Color::from_rgba8(232, 164, 64, 255);
const COLD: Color = Color::from_rgba8(150, 190, 200, 255);
const LOAD: Color = Color::from_rgba8(170, 150, 110, 255);
const HEAVY: Color = Color::from_rgba8(200, 80, 60, 255);
const DISTURBANCE: Color = Color::from_rgba8(230, 114, 68, 255);
const EMPTY: Color = Color::from_rgba8(30, 34, 34, 230);
const BACKING: Color = Color::from_rgba8(10, 10, 10, 216);
const WOUND_LIGHT: Color = Color::from_rgba8(220, 170, 70, 255);
const WOUND_SERIOUS: Color = Color::from_rgba8(200, 50, 40, 255);
const WHOLE: Color = Color::from_rgba8(110, 130, 120, 255);

/// Drawing and hit testing both require the minimap to be visible as well.
pub(crate) fn country_button_shown(game: &Game) -> bool {
    game.playing
        && game.world.first_field_surface()
        && !game.choosing_tile()
        && game.world.death().is_none()
        && !game.world.player().health.is_down()
        && !game.world.road_waits()
        && !game.context_open()
        && game.sister_portrait().is_none()
}

/// A cell of the hand bar: main hand, off hand, then the belt's two.
fn hand_cell(n: usize) -> Rect2 {
    Rect2::new(
        HAND_ORIGIN + Vector2::new(n as f32 * 52.0, 0.0),
        Vector2::splat(HAND_CELL),
    )
}

/// A row of the list of moves, over the hand bar.
fn move_row(n: usize, rows: usize) -> Rect2 {
    front::rect(
        HAND_ORIGIN.x - 6.0,
        HAND_ORIGIN.y - 22.0 - (rows - n) as f32 * 24.0,
        4.0 * 52.0 + 4.0,
        23.0,
    )
}

/// Whether the moves of the weapon in hand are listed: not in camp, nor
/// where something else has that part of the screen.
fn moves_shown(game: &Game) -> usize {
    let hidden = game.world.at_camp()
        || game.inventory_visible()
        || game.sister_portrait().is_some()
        || game.world.player().health.is_down();
    if hidden {
        0
    } else {
        game.world.weapon_moves().len()
    }
}

/// The move under a point of the screen.
pub(crate) fn move_at(game: &Game, point: Vector2) -> Option<usize> {
    let rows = moves_shown(game);
    (0..rows).find(|n| move_row(*n, rows).contains_point(point))
}

/// The cell of the hand bar under a point of the screen.
pub(crate) fn hand_at(point: Vector2) -> Option<usize> {
    (0..4).find(|&n| hand_cell(n).contains_point(point))
}

/// What a cell of the hand bar holds.
pub(crate) fn in_hand(world: &World, n: usize) -> Option<dungeon_core::ItemId> {
    match n {
        0 => world.player().equipment[EquipSlot::MainHand.index()],
        1 => world.player().equipment[EquipSlot::OffHand.index()],
        n => world.belt_slot(n - 2),
    }
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct HudUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    /// Whether the minimap is drawn (not under the sheet or a panel).
    pub(crate) mini: bool,
    /// A move whose note is shown without a pointer, for the test scripts.
    pub(crate) noted: Option<usize>,
}

#[godot_api]
impl IControl for HudUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            mini: true,
            noted: None,
        }
    }

    fn draw(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        if !game.playing {
            return;
        }
        let world = &game.world;
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, size: i32, color: Color| {
            if let Some(font) = &font {
                c.draw_string_ex(font, at, s)
                    .font_size(size)
                    .modulate(color)
                    .done();
            }
        };

        // A window with everything on it: what lies behind steps back.
        if game.wide_window() {
            let view = self.base().get_viewport_rect();
            c.draw_rect(view, Color::from_rgba8(6, 5, 6, 150));
            return;
        }

        // Dread first, so that everything else sits over it.
        edges(&mut c, world, game.anim_time);

        // Under the log, a shade that ends with its longest line.
        if let Some(area) = game.log_area() {
            log_shade(&mut c, area);
        }

        // ---- the strip --------------------------------------------------
        let bars = strip(world);
        c.draw_rect(
            Rect2::new(STRIP, Vector2::new(strip_width(world), 40.0)),
            BACKING,
        );
        let mut x = STRIP.x + 8.0;
        for bar in &bars {
            let top = STRIP.y + 1.0;
            text(
                &mut c,
                Vector2::new(x, top + 11.0),
                &bar.label,
                14,
                front::FAINT,
            );
            text(
                &mut c,
                Vector2::new(x, top + 25.0),
                &bar.value,
                15,
                front::INK,
            );
            let area = front::rect(x, top + 29.0, BAR_W, BAR_H);
            c.draw_rect(area, EMPTY);
            let filled = (bar.fill.clamp(0.0, 1.0) * BAR_W).round();
            c.draw_rect(front::rect(x, area.position.y, filled, BAR_H), bar.color);
            x += BAR_W + 8.0;
        }
        // Wounds by where they are: head, body, legs.
        let figure = Vector2::new(x + 10.0, STRIP.y + 4.0);
        wounds(&mut c, world, figure);
        // The sun or the moon, and how far it has gone.
        day(&mut c, world, Vector2::new(x + 64.0, STRIP.y + 20.0));

        if let Some(path) = game.sister_portrait() {
            if let Some(portrait) = game.art.sheet(path) {
                // Native pixels doubled, between the minimap and the hand bar.
                let frame = front::rect(1050., 172., 216., 216.);
                let mut page = front::Page::overlay(self.to_gd().upcast());
                let (back, halo, trim) =
                    if path.ends_with("maelis") || path.ends_with("maelis_sleeping") {
                        (
                            Color::from_rgba8(33, 55, 81, 255),
                            Color::from_rgba8(64, 116, 120, 255),
                            COLD,
                        )
                    } else {
                        (
                            Color::from_rgba8(53, 20, 45, 255),
                            Color::from_rgba8(126, 40, 59, 255),
                            front::GOLD,
                        )
                    };
                page.c.draw_rect(frame, back);
                page.c.draw_circle(frame.center(), 88., halo);
                page.c.draw_texture_rect(&portrait, frame.grow(-12.), false);
                page.outline(frame, trim);
                page.outline(frame.grow(-6.), trim);
                for dx in [-1., 1.] {
                    for dy in [-1., 1.] {
                        let corner = frame.center() + Vector2::new(dx, dy) * 102.;
                        page.jewel(corner, 8., trim);
                        page.jewel(corner, 5., halo);
                    }
                }
            }
        }

        // ---- the hand bar ----------------------------------------------
        // The pack already draws both hands and the belt beside the figure.
        if !game.inventory_visible() {
            let art = &game.art;
            let cells = ["Main", "Off", "1", "2"].map(String::from);
            c.draw_rect(
                Rect2::new(
                    HAND_ORIGIN - Vector2::new(6.0, 18.0),
                    Vector2::new(4.0 * 52.0 + 4.0, HAND_CELL + 26.0),
                ),
                BACKING,
            );
            for (n, label) in cells.iter().enumerate() {
                let area = hand_cell(n);
                let at = area.position;
                c.draw_rect(area, front::RAISED);
                c.draw_rect_ex(area, if n >= 2 { front::GOLD } else { front::LINE })
                    .filled(false)
                    .width(1.0)
                    .done();
                text(
                    &mut c,
                    at + Vector2::new(2.0, -4.0),
                    label,
                    13,
                    front::FAINT,
                );
                if let Some(item) = in_hand(world, n) {
                    let it = world.item(item);
                    if !art.inventory_item(&mut c, it, area.grow(-4.0)) {
                        crate::paint::item(
                            &mut c,
                            it.kind,
                            area.grow(-6.0).position,
                            area.grow(-6.0).size,
                        );
                    }
                    if it.count > 1 {
                        text(
                            &mut c,
                            at + Vector2::new(HAND_CELL - 16.0, HAND_CELL - 4.0),
                            &it.count.to_string(),
                            12,
                            front::INK,
                        );
                    }
                    if it.lit {
                        c.draw_circle(at + Vector2::new(HAND_CELL - 6.0, 6.0), 3.0, FLAME);
                    }
                }
            }
        }

        // ---- the moves of the weapon in hand -----------------------------
        let rows = moves_shown(&game);
        if rows > 0 {
            let mut page = front::Page::overlay(self.to_gd().upcast());
            let pointer = self.base().get_local_mouse_position();
            for (n, m) in world.weapon_moves().into_iter().enumerate() {
                let area = move_row(n, rows);
                let known = world.player().character.can_make(&m);
                let ready = game
                    .live_target()
                    .is_some_and(|t| world.move_barred(t, m.id).is_none());
                page.c.draw_rect(area, BACKING);
                if ready {
                    page.outline(area, front::GOLD);
                }
                let ink = if ready { front::INK } else { front::FAINT };
                let at = area.position;
                page.text(
                    at.x + 7.0,
                    at.y + 17.0,
                    &(n + 3).to_string(),
                    12,
                    front::GOLD,
                );
                page.fit_left(
                    front::rect(at.x + 24.0, at.y + 5.0, 98.0, 18.0),
                    m.id.name(),
                    12,
                    ink,
                );
                let right = if known {
                    format!("{} stamina", m.id.rule().stamina)
                } else {
                    format!("opens at {}", m.rating)
                };
                page.fit_left(
                    front::rect(at.x + 124.0, at.y + 5.0, 88.0, 18.0),
                    &right,
                    12,
                    front::FAINT,
                );
            }
            // What the one under the pointer does, under the hand bar, clear of the
            // fight.
            let under = self.noted.or_else(|| move_at(&game, pointer));
            if let Some(n) = under.filter(|n| *n < rows && !game.context_open()) {
                let m = world.weapon_moves()[n];
                let bar = game
                    .live_target()
                    .and_then(|t| world.move_barred(t, m.id))
                    .or_else(|| (!world.player().character.can_make(&m)).then(|| m.need()))
                    .unwrap_or_else(|| m.id.price());
                let area = front::rect(706.0, HAND_ORIGIN.y + HAND_CELL + 16.0, 566.0, 47.0);
                page.c.draw_rect(area, BACKING);
                page.outline(area, front::LINE);
                let line =
                    |y: f32| front::rect(area.position.x + 10.0, area.position.y + y, 540.0, 18.0);
                page.fit_left(line(6.0), &m.id.words().note, 12, front::INK);
                page.fit_left(line(26.0), &bar, 12, front::FAINT);
            }
        }

        // Stack the country button, target and burial caption below the map.
        let mut below = MINI.end().y;
        if self.mini && country_button_shown(&game) {
            let mut page = front::Page::overlay(self.to_gd().upcast());
            page.button(
                COUNTRY_BUTTON,
                &dungeon_core::country::words().exit_field,
                16,
                COUNTRY_BUTTON.contains_point(self.base().get_local_mouse_position()),
            );
            below = COUNTRY_BUTTON.end().y;
        }

        // ---- the marked target -------------------------------------------
        let shown = !game.inventory_visible() && game.sister_portrait().is_none();
        if let Some(target) = game
            .live_target()
            .filter(|_| shown && world.death().is_none())
        {
            let area = front::rect(MINI.end().x - TARGET_W, below + 6.0, TARGET_W, TARGET_H);
            let mut page = front::Page::overlay(self.to_gd().upcast());
            crate::melee_ui::target(&mut page, world, &world.coming(), target, area);
            below = area.end().y;
        }

        // ---- the work in hand -------------------------------------------
        if let Some(work) = world.task_progress() {
            let size = Vector2::new(WORK_W, 46.0);
            let at = STRIP + Vector2::new(0.0, 46.0);
            c.draw_rect(Rect2::new(at, size), BACKING);
            let mut head = front::capitalised(&work.doing);
            if work.total > 0 {
                head += &format!(", {} of {}", work.done, work.total);
                head += if work.stamina > 0 { " turns" } else { "" };
            }
            text(&mut c, at + Vector2::new(8.0, 15.0), &head, 13, front::INK);
            let area = front::rect(at.x + 8.0, at.y + 21.0, size.x - 16.0, 8.0);
            c.draw_rect(area, EMPTY);
            let share = if work.total > 0 {
                work.done as f32 / work.total as f32
            } else {
                0.0
            };
            let fill = if work.stamina > 0 { FLAME } else { STAMINA };
            c.draw_rect(
                front::rect(
                    area.position.x,
                    area.position.y,
                    (share.clamp(0.0, 1.0) * area.size.x).round(),
                    8.0,
                ),
                fill,
            );
            c.draw_rect_ex(area, front::LINE)
                .filled(false)
                .width(1.0)
                .done();
            let mut foot = String::new();
            if work.stamina > 0 {
                foot += &format!("costs {} stamina   ", work.stamina);
            }
            if work.loudness > 0 {
                foot += &format!("noise {}   ", work.loudness);
            }
            foot += "any key stops";
            text(
                &mut c,
                at + Vector2::new(8.0, 42.0),
                &foot,
                12,
                front::FAINT,
            );
        }

        // ---- the minimap -----------------------------------------------
        if self.mini {
            minimap(&mut c, world);
            if let Some(name) = game.burial_caption() {
                let mut page = front::Page::overlay(self.to_gd().upcast());
                let name = front::capitalised(&name);
                let lines = page.lines(&name, MINI.size.x - 10., 11);
                let tall = if lines > 1 {
                    8. + 16. * lines as f32
                } else {
                    28.
                };
                let area = front::rect(MINI.position.x, below + 3., MINI.size.x, tall);
                c.draw_rect(area, BACKING);
                page.outline(area, front::LINE);
                if lines > 1 {
                    // The first line's baseline is the top of a paragraph.
                    let text = front::rect(
                        area.position.x + 5.,
                        area.position.y + 17.,
                        area.size.x - 10.,
                        area.size.y - 10.,
                    );
                    page.paragraph(text, &name, 11, front::GOLD);
                } else {
                    page.fit_center(area.grow(-5.), &name, 14, front::GOLD);
                }
            }
        }
    }
}

/// The shade under the log, which fades out to the right and at the top.
fn log_shade(c: &mut Gd<CanvasItem>, area: Rect2) {
    const FADE: f32 = 56.0;
    let dark = Color::from_rgba8(8, 7, 7, 150);
    let clear = Color::from_rgba8(8, 7, 7, 0);
    let (a, b) = (area.position, area.end());
    let edge = b.x + FADE;
    let quads = [
        (
            [a, Vector2::new(b.x, a.y), b, Vector2::new(a.x, b.y)],
            [dark; 4],
        ),
        (
            [
                Vector2::new(b.x, a.y),
                Vector2::new(edge, a.y),
                Vector2::new(edge, b.y),
                b,
            ],
            [dark, clear, clear, dark],
        ),
    ];
    for (points, colours) in quads {
        c.draw_polygon(
            &PackedVector2Array::from(&points[..]),
            &PackedColorArray::from(&colours[..]),
        );
    }
}

/// How far the strip reaches: four bars or five, the figure and the day.
pub(crate) fn strip_width(world: &World) -> f32 {
    let bars = 4 + usize::from(world.cairn_disturbance().is_some());
    bars as f32 * (BAR_W + 8.0) + 8.0 + 64.0 + 52.0
}

/// One bar of the strip.
struct Bar {
    label: String,
    value: String,
    fill: f32,
    color: Color,
}

fn strip(world: &World) -> Vec<Bar> {
    let player = world.player();
    let mut bars = Vec::new();
    let most = player.stamina_max().max(1);
    bars.push(Bar {
        label: "Stamina".into(),
        value: format!("{} of {}", player.stamina, most),
        fill: player.stamina as f32 / most as f32,
        color: STAMINA,
    });
    let nerve = world.nerve().max(1);
    bars.push(Bar {
        label: "Dread / Nerve".into(),
        value: format!("{} of {}", player.dread, nerve),
        fill: player.dread as f32 / nerve as f32,
        color: DREAD,
    });
    let (value, fill, color) = match world.carried_light() {
        Some(item) if world.item(item).shines() => (
            dungeon_core::spells::line("ritual_ui_eternal").to_owned(),
            1.,
            COLD,
        ),
        Some(item) => {
            let item = world.item(item);
            let full = item.kind.burn_turns().max(1);
            (
                format!("{}, {} turns", item.kind.name(), item.fuel),
                item.fuel as f32 / full as f32,
                FLAME,
            )
        }
        None if world.orb_radius().is_some() => {
            let (label, fill) = world.orb_meter().unwrap();
            (label, fill, COLD)
        }
        None if world.corpse_light() => {
            let full = dungeon_core::rite::rites().light_turns.max(1);
            (
                format!("corpse-light, {}", world.corpse_light_left()),
                world.corpse_light_left() as f32 / full as f32,
                COLD,
            )
        }
        None if world.darkened() => ("put out".into(), 0.0, COLD),
        None => ("none".into(), 0.0, FLAME),
    };
    bars.push(Bar {
        label: "Light".into(),
        value,
        fill,
        color,
    });
    let limit = world.carry_limit().max(1);
    let weight = world.carried_weight();
    bars.push(Bar {
        label: "Load".into(),
        value: format!(
            "{} of {}",
            dungeon_core::stones(weight),
            dungeon_core::stones(limit)
        ),
        fill: weight as f32 / limit as f32,
        color: if world.burden() == dungeon_core::Burden::Unburdened {
            LOAD
        } else {
            HEAVY
        },
    });
    if let Some(level) = world.cairn_disturbance() {
        bars.push(Bar {
            label: world.cairn_label().into(),
            value: format!("{level} of 100"),
            fill: level as f32 / 100.,
            color: DISTURBANCE,
        });
    }
    bars
}

/// A small figure, its head, body and legs coloured by the worst wound
/// on each.
fn wounds(c: &mut Gd<CanvasItem>, world: &World, at: Vector2) {
    let health = &world.player().health;
    let worst = |place: Location| {
        let mut colour = WHOLE;
        for w in health.wounds.iter().filter(|w| w.location == place) {
            colour = match w.severity {
                Severity::Serious => WOUND_SERIOUS,
                Severity::Light if colour != WOUND_SERIOUS => WOUND_LIGHT,
                _ => colour,
            };
        }
        colour
    };
    c.draw_circle(at + Vector2::new(8.0, 5.0), 4.5, worst(Location::Head));
    c.draw_rect(
        front::rect(at.x + 3.0, at.y + 11.0, 10.0, 12.0),
        worst(Location::Body),
    );
    c.draw_rect(
        front::rect(at.x + 3.0, at.y + 24.0, 4.0, 10.0),
        worst(Location::Legs),
    );
    c.draw_rect(
        front::rect(at.x + 9.0, at.y + 24.0, 4.0, 10.0),
        worst(Location::Legs),
    );
    if health.is_bleeding() || health.dying.is_some() {
        c.draw_circle(at + Vector2::new(18.0, 30.0), 3.0, WOUND_SERIOUS);
    }
}

/// The day as an arc: the sun climbing and setting, or the moon.
fn day(c: &mut Gd<CanvasItem>, world: &World, centre: Vector2) {
    use dungeon_core::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
    let t = turn_of_day(world.turn());
    let (part, colour) = if t < DAY_TURNS {
        (t as f32 / DAY_TURNS as f32, front::GOLD)
    } else {
        ((t - DAY_TURNS) as f32 / NIGHT_TURNS as f32, COLD)
    };
    let radius = 16.0;
    c.draw_arc(
        centre + Vector2::new(0.0, 6.0),
        radius,
        std::f32::consts::PI,
        std::f32::consts::TAU,
        16,
        front::LINE,
    );
    let angle = std::f32::consts::PI * (1.0 + part);
    let body = centre + Vector2::new(0.0, 6.0) + Vector2::new(angle.cos(), angle.sin()) * radius;
    c.draw_circle(body, 4.0, colour);
}

/// What stands in the open country, for the small maps.
pub(crate) fn growth_colour(tile: dungeon_core::Tile) -> Option<[u8; 3]> {
    use dungeon_core::{Growth, Tile};
    match tile {
        Tile::Tree { variant } => Some(
            match Growth::ALL[variant as usize / 8 % Growth::ALL.len()] {
                Growth::Oak => [44, 64, 28],
                Growth::Pine => [28, 52, 44],
                Growth::Thorn => [52, 62, 42],
                Growth::Dead => [74, 56, 40],
                Growth::Hedge => [38, 58, 24],
                Growth::Birch => [116, 124, 56],
                Growth::Fir => [36, 64, 54],
                Growth::Willow => [92, 108, 82],
                Growth::Rowan => [104, 54, 36],
                Growth::Young => [32, 58, 46],
                Growth::Log | Growth::Stump => [82, 60, 42],
                Growth::Boulder => [118, 112, 98],
            },
        ),
        Tile::Crag { .. } => Some([124, 118, 104]),
        _ => None,
    }
}

/// The colour that what is sown gives a plot, seen from afar, and the bare
/// earth of a path of the animals.
pub(crate) fn sown_colour(world: &World, pos: dungeon_core::GridPos) -> Option<[u8; 3]> {
    use dungeon_core::ground::Crop;
    match world.crop_on(pos) {
        Some(Crop::Wheat) => Some([150, 122, 52]),
        Some(Crop::Green) => Some([92, 112, 52]),
        Some(Crop::Cabbage | Crop::Turnip) => Some([62, 88, 58]),
        Some(Crop::Onion) => Some([124, 92, 48]),
        Some(Crop::Stubble) => None,
        None => world.on_game_trail(pos).then_some([116, 96, 62]),
    }
}

/// Show the common slope under the individual barrows at low zoom.
pub(crate) fn moor_colour(world: &World, pos: dungeon_core::GridPos) -> [u8; 3] {
    use dungeon_core::Cover;
    if let Some(sown) = sown_colour(world, pos) {
        return sown;
    }
    match world.levels[pos.level].tile(pos.x, pos.y).cover() {
        Some(Cover::Heather) => return [74, 72, 62],
        Some(Cover::Bracken) => return [92, 66, 38],
        Some(Cover::Sedge) => return [76, 94, 50],
        Some(Cover::Scree) => return [90, 88, 78],
        Some(Cover::Peat) => return [56, 44, 36],
        Some(Cover::Plough) => return [98, 76, 48],
        // High turf takes the light of the hill it is on, if any.
        Some(Cover::HighTurf) if world.crown().is_none() => return [92, 104, 58],
        _ => {}
    }
    let Some((center, radius)) = world.crown().filter(|(p, _)| p.level == pos.level) else {
        return [58, 82, 44];
    };
    let (dx, dy) = ((pos.x - center.x) as f32, (pos.y - center.y) as f32);
    let d = (dx * dx + dy * dy).sqrt() / radius as f32;
    if d > 1.04 {
        return [58, 82, 44];
    }
    let shade = (dx + dy) / radius as f32;
    let tone = if d > 0.96 {
        0.
    } else if d > 0.8 {
        24. - shade * 16.
    } else {
        41. - 16. * d - 9. * shade
    } as u8;
    [42 + tone, 60 + tone, 39 + tone / 3]
}

/// Raise the crown out of the stone ring on both maps.
pub(crate) fn hill_colour(world: &World, pos: dungeon_core::GridPos) -> [u8; 3] {
    // Keep the western shoulder bright and the eastern edge in shade,
    // following the same light as the turf on the field.
    let height = |dx, dy| {
        world.hill_height(dungeon_core::GridPos::new(
            pos.level,
            pos.x + dx,
            pos.y + dy,
        ))
    };
    let slope = height(1, 0) + height(0, 1) - height(-1, 0) - height(0, -1);
    let tone = (38. + 55. * height(0, 0) + 35. * slope).clamp(0., 130.) as u8;
    [58 + tone, 65 + tone, 51 + tone / 3]
}

/// The explored part of the level around the looter, with chalk marks,
/// known traps and the ways up and down.
fn minimap(c: &mut Gd<CanvasItem>, world: &World) {
    let here = world.player().pos;
    let level = world.current_level();
    c.draw_rect(MINI, BACKING);
    c.draw_rect_ex(MINI, front::LINE)
        .filled(false)
        .width(1.0)
        .done();
    let cols = (MINI.size.x / MINI_CELL) as i32;
    let rows = (MINI.size.y / MINI_CELL) as i32;
    let left = (here.x - cols / 2).clamp(0, (level.width - cols).max(0));
    let top = (here.y - rows / 2).clamp(0, (level.height - rows).max(0));
    let at = |x: i32, y: i32| {
        MINI.position + Vector2::new((x - left) as f32 * MINI_CELL, (y - top) as f32 * MINI_CELL)
    };
    let floor = Color::from_rgba8(98, 106, 100, 255);
    let wall = Color::from_rgba8(176, 170, 150, 255);
    let stair = Color::from_rgba8(110, 170, 230, 255);
    for y in top..(top + rows).min(level.height) {
        for x in left..(left + cols).min(level.width) {
            if !level.is_remembered(x, y) {
                continue;
            }
            let Some(cell) = level.cell(x, y) else {
                continue;
            };
            let tile = crate::crypt::visible_tile(world, cell);
            let spot = dungeon_core::GridPos::new(here.level, x, y);
            let colour = if tile.level_change().is_some() {
                stair
            } else if let Some(stands) = crate::landmarks::on_the_minimap(world, spot) {
                if stands {
                    wall
                } else {
                    floor
                }
            } else if world.at_camp() && world.camp_tile(spot) == Some('>') {
                // The signpost is the way out of the camp.
                stair
            } else if let Some(plot) = world.camp_plot(spot) {
                // The alehouse is the landmark, as red as its roof.
                if plot.site == dungeon_core::settlement::Site::Inn {
                    Color::from_rgba8(168, 58, 44, 255)
                } else {
                    Color::from_rgba8(150, 98, 52, 255)
                }
            } else if matches!(tile, dungeon_core::Tile::Mound(_)) {
                let [r, g, b] = hill_colour(world, dungeon_core::GridPos::new(here.level, x, y));
                Color::from_rgba8(r, g, b, 255)
            } else if matches!(tile, dungeon_core::Tile::Grass { .. }) {
                let [r, g, b] = moor_colour(world, dungeon_core::GridPos::new(here.level, x, y));
                Color::from_rgba8(r, g, b, 255)
            } else if matches!(tile, dungeon_core::Tile::Bog { .. }) {
                Color::from_rgba8(30, 40, 38, 255)
            } else if matches!(tile, dungeon_core::Tile::Boards { .. }) {
                Color::from_rgba8(142, 122, 86, 255)
            } else if let dungeon_core::Tile::Water { deep } = tile {
                if deep {
                    Color::from_rgba8(34, 60, 96, 255)
                } else {
                    Color::from_rgba8(58, 96, 122, 255)
                }
            } else if tile == dungeon_core::Tile::Chasm {
                Color::from_rgba8(16, 13, 20, 255)
            } else if let Some([r, g, b]) = growth_colour(tile) {
                Color::from_rgba8(r, g, b, 255)
            } else if tile == dungeon_core::Tile::Path
                && (world.at_camp() || world.on_open_land(spot))
            {
                Color::from_rgba8(142, 122, 86, 255)
            } else if tile.is_walkable() {
                floor
            } else {
                wall
            };
            let colour = if world.past_the_edge(dungeon_core::GridPos::new(here.level, x, y)) {
                colour.darkened(0.55)
            } else {
                colour
            };
            c.draw_rect(Rect2::new(at(x, y), Vector2::splat(MINI_CELL)), colour);
        }
    }
    let inside = |p: dungeon_core::GridPos| {
        p.level == here.level && p.x >= left && p.y >= top && p.x < left + cols && p.y < top + rows
    };
    for mark in world.marks().iter().filter(|m| inside(m.pos)) {
        let colour = if mark.chalk {
            front::LIGHT
        } else {
            front::GOLD
        };
        c.draw_rect(
            Rect2::new(at(mark.pos.x, mark.pos.y), Vector2::splat(MINI_CELL)),
            colour,
        );
    }
    for trap in world.traps().iter().filter(|t| t.found && inside(t.pos)) {
        let colour = if trap.is_armed() {
            WOUND_SERIOUS
        } else {
            front::FAINT
        };
        c.draw_rect(
            Rect2::new(at(trap.pos.x, trap.pos.y), Vector2::splat(MINI_CELL)),
            colour,
        );
    }
    c.draw_circle(
        at(here.x, here.y) + Vector2::splat(MINI_CELL / 2.0),
        3.0,
        front::GOLD,
    );
}

/// Dread closing in: a dark ring at the edges that thickens and
/// breathes as the looter's nerve runs out. It never covers the middle.
fn edges(c: &mut Gd<CanvasItem>, world: &World, time: f64) {
    let player = world.player();
    let nerve = world.nerve().max(1) as f32;
    let share = (player.dread as f32 / nerve).clamp(0.0, 1.0);
    if share < 0.25 {
        return;
    }
    let breath = ((time * 1.7).sin() as f32 * 0.5 + 0.5) * share;
    let depth = 24.0 + 90.0 * share + 14.0 * breath;
    let steps = 10;
    for i in 0..steps {
        let inset = depth * i as f32 / steps as f32;
        let fade = 1.0 - i as f32 / steps as f32;
        let alpha = 0.45 * share * fade * fade;
        let colour = Color::from_rgba(0.22, 0.0, 0.10, alpha);
        let w = 1280.0;
        let h = 720.0;
        let band = depth / steps as f32;
        c.draw_rect(front::rect(0.0, inset, w, band), colour);
        c.draw_rect(front::rect(0.0, h - inset - band, w, band), colour);
        c.draw_rect(front::rect(inset, 0.0, band, h), colour);
        c.draw_rect(front::rect(w - inset - band, 0.0, band, h), colour);
    }
}
