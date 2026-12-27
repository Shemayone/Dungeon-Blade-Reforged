//! The map of the country round the camp: the drawn land under a net of
//! hexagons, the fields the looter knows of, and the looter on their way.
//! A hexagon is chosen and walked to, one stretch at a time; what the
//! stretch costs and brings comes from the rules (`country.rs` in the
//! core). The map stays open for as long as the looter is out there.

use std::collections::VecDeque;

use dungeon_core::country::{self, Country, Hex, LabelKind};
use dungeon_core::delves::Delve;
use dungeon_core::homes::Home;
use dungeon_core::landmarks::Landmark;
use dungeon_core::light::DayPhase;
use dungeon_core::wayside::Tomb;
use godot::classes::canvas_item::TextureFilter;
use godot::classes::{
    CanvasItem, Control, Font, IControl, InputEvent, InputEventMouseButton, InputEventMouseMotion,
};
use godot::global::{HorizontalAlignment, Key, MouseButton, MouseButtonMask};
use godot::prelude::*;

use crate::art::Art;
use crate::front::{
    capitalised, rect, Page, FAINT, GOLD, INK, LIGHT, LINE, PAGE, RAISED, SELECTED,
};
use crate::game::Game;

/// The picture of `tools/art/country.py`, and how its hexagons lie.
const LAND: Vector2 = Vector2::new(1896.0, 1037.0);
const MARK: Vector2 = Vector2::new(96.0, 90.0);
const MARKS_ACROSS: usize = 6;
/// The frame of the town the camp may become.
const TOWN: usize = 17;
const LONE: usize = 18;
const VILLAGE: usize = 21;
/// The camp with its palisade all round.
const FENCED: usize = 22;
/// The lone tombs have a sheet of their own.
const TOMBS: usize = 100;
/// And so have the stone circle and the tower.
const LANDMARKS: usize = 200;
/// And the kept houses.
const HOUSES: usize = 300;
/// And the households.
const HOMES: usize = 400;
const HALF_WIDE: f32 = 48.0;
const HALF_HIGH: f32 = 41.5;

/// The window on the land, and the column beside it.
const VIEW: Rect2 = rect(24.0, 74.0, 872.0, 568.0);
const SIDE: Rect2 = rect(914.0, 74.0, 342.0, 568.0);
const PICTURE: Rect2 = rect(914.0, 128.0, 342.0, 132.0);
const FIRST_BUTTON: Rect2 = rect(914.0, 440.0, 342.0, 40.0);
const SECOND_BUTTON: Rect2 = rect(914.0, 486.0, 167.0, 30.0);
const THIRD_BUTTON: Rect2 = rect(1089.0, 486.0, 167.0, 30.0);
/// Closer, farther and the whole map, in the corner of the window.
const ZOOMS: [Rect2; 3] = [
    rect(714.0, 602.0, 34.0, 32.0),
    rect(752.0, 602.0, 34.0, 32.0),
    rect(790.0, 602.0, 98.0, 32.0),
];
const DARK: Color = Color::from_rgba8(26, 18, 10, 255);

/// Seconds a stretch takes on the screen, and a glide of the view.
const STRETCH: f32 = 0.3;
const GLIDE: f32 = 0.38;

/// A field as the map shows it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Spot {
    pub slot: usize,
    pub name: String,
    pub at: Hex,
    /// Its frame of the marks.
    pub mark: usize,
    pub deep: bool,
    pub known: bool,
    pub visited: bool,
    /// The field in hand, which the camp's trail leads to now.
    pub here: bool,
    /// Its kind and its ring, in words.
    pub kind: String,
    pub note: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RegionData {
    pub here: Hex,
    /// Out in the country, not in camp or among the mounds.
    pub abroad: bool,
    pub camp: String,
    pub seen: Vec<bool>,
    pub spots: Vec<Spot>,
    /// Lone cairns seen on the moor, and how many to a hexagon.
    pub cairns: Vec<(Hex, u8)>,
    /// The lone tombs the looter knows of, and whether they were in them.
    pub tombs: Vec<(Hex, Tomb, bool)>,
    /// The palisade stands all round the camp.
    pub fenced: bool,
    /// The stone circle and the tower, and whether they have been there.
    pub landmarks: Vec<(Hex, Landmark, bool)>,
    /// The kept houses, whether they have been in, and whether they have
    /// what was kept there.
    pub houses: Vec<(Hex, Delve, bool, bool)>,
    /// The households that are not of the village, and whether they have
    /// been there.
    pub homes: Vec<(Hex, Home, bool)>,
    /// What the button for herbs says, where any grow, and whether they
    /// can be looked for now.
    pub herbs: Option<(String, bool)>,
    /// What the looter found on the hexagons they walked: the small places
    /// and the beasts of prey.
    pub finds: Vec<(Hex, String)>,
    /// The looter can go down onto the ground they stand on.
    pub ground: bool,
    /// Why nobody can set out now, if they cannot.
    pub held: String,
    /// The day, the purse and how the looter does.
    pub stats: String,
    /// What each hexagon costs the looter as they go now, in percent of
    /// what it costs on foot.
    pub pace: Vec<u32>,
    /// There is a horse or a mule to mount.
    pub beasts: bool,
    pub phase: DayPhase,
    /// The sheet of the looter's face.
    pub face: String,
    /// The world after the ending, by its key, and the ending's title.
    pub after: Option<&'static str>,
    pub after_title: String,
}

impl RegionData {
    /// The turns to a hexagon as the looter goes now.
    fn way_to(&self, h: Hex) -> Option<u64> {
        country::map().paced(self.here, h, |h| self.pace[h as usize])
    }
}

/// Where the view looks: the middle of it on the picture, and how large.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    at: Vector2,
    zoom: f32,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct RegionUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    data: Option<RegionData>,
    /// The window on the land. A node of its own, for the clipping and for
    /// a smoother picture from far off.
    window: Option<Gd<Control>>,
    pick: Hex,
    hover: Option<Hex>,
    look: Look,
    glide: Option<(Look, Look, f32)>,
    /// The way still to walk, and how far along its first stretch.
    way: VecDeque<Hex>,
    along: f32,
    /// The stretch is walked and the rules have been asked.
    asked: bool,
    /// The ways to the known fields, by their hexagons.
    trails: Vec<(Vec<Hex>, bool)>,
    journal: Vec<String>,
    /// Where the button went down, the look then, and how far it moved.
    drag: Option<(Vector2, Look, f32)>,
    glow: f32,
}

fn middle(h: Hex) -> Vector2 {
    let (q, r) = country::map().place(h);
    let low = if q & 1 == 1 { 41.0 } else { 0.0 };
    Vector2::new(48.0 + q as f32 * 72.0, 42.0 + r as f32 * 83.0 + low)
}

fn corners(at: Vector2, zoom: f32, inside: f32) -> PackedVector2Array {
    let (a, b) = (HALF_WIDE * zoom - inside, HALF_HIGH * zoom - inside * 0.87);
    let ring = [
        (1.0, 0.0),
        (0.5, 1.0),
        (-0.5, 1.0),
        (-1.0, 0.0),
        (-0.5, -1.0),
        (0.5, -1.0),
    ];
    let points: Vec<Vector2> = ring
        .iter()
        .chain(&ring[..1])
        .map(|(x, y)| at + Vector2::new(x * a, y * b))
        .collect();
    PackedVector2Array::from(&points[..])
}

/// The hexagon under a point of the picture.
fn hex_at(m: &Country, p: Vector2) -> Option<Hex> {
    m.hexes()
        .map(|h| (h, (middle(h) - p).length()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, far)| *far < HALF_WIDE)
        .map(|(h, _)| h)
}

fn whole() -> f32 {
    VIEW.size.x / LAND.x
}

fn zooms() -> [f32; 6] {
    [whole(), 0.75, 1.0, 1.5, 2.0, 3.0]
}

/// Keeps the window on the picture.
fn held_in(mut look: Look) -> Look {
    look.zoom = look.zoom.clamp(whole(), 3.0);
    let half = VIEW.size / 2.0 / look.zoom;
    let hold = |at: f32, half: f32, all: f32| {
        if half * 2.0 >= all {
            all / 2.0
        } else {
            at.clamp(half, all - half)
        }
    };
    look.at.x = hold(look.at.x, half.x, LAND.x);
    look.at.y = hold(look.at.y, half.y, LAND.y);
    look
}

#[godot_api]
impl IControl for RegionUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            data: None,
            window: None,
            pick: 0,
            hover: None,
            look: Look {
                at: LAND / 2.0,
                zoom: 1.0,
            },
            glide: None,
            way: VecDeque::new(),
            along: 0.0,
            asked: false,
            trails: Vec::new(),
            journal: Vec::new(),
            drag: None,
            glow: 0.0,
        }
    }

    fn ready(&mut self) {
        let mut window = Control::new_alloc();
        window.set_position(VIEW.position);
        window.set_size(VIEW.size);
        window.set_clip_contents(true);
        window.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        window.connect(
            "draw",
            &Callable::from_object_method(&self.to_gd(), "draw_land"),
        );
        self.base_mut().add_child(&window);
        self.window = Some(window);
    }

    fn process(&mut self, delta: f64) {
        if !self.base().is_visible() {
            return;
        }
        let delta = delta as f32;
        self.glow += delta;
        let mut moved = self
            .data
            .as_ref()
            .is_some_and(|d| d.after == Some("new_serpent"));
        if let Some((from, to, t)) = &mut self.glide {
            *t = (*t + delta / GLIDE).min(1.0);
            let e = *t * *t * (3.0 - 2.0 * *t);
            self.look = held_in(Look {
                at: from.at + (to.at - from.at) * e,
                zoom: from.zoom * (to.zoom / from.zoom).powf(e),
            });
            if *t >= 1.0 {
                self.glide = None;
            }
            moved = true;
        }
        if let (Some(to), false) = (self.way.front().copied(), self.asked) {
            self.along = (self.along + delta / STRETCH).min(1.0);
            self.follow();
            if self.along >= 1.0 {
                self.asked = true;
                if let Some(mut game) = self.game.clone() {
                    game.call_deferred("country_step", &[(to as i32).to_variant()]);
                }
            }
            moved = true;
        }
        if moved {
            self.redraw();
        }
    }

    fn draw(&mut self) {
        let Some(data) = self.data.clone() else {
            return;
        };
        let Some(game) = self.game.clone() else {
            return;
        };
        let game = game.bind();
        let (m, t) = (country::map(), country::words());
        let mut p = Page::new(self.to_gd().upcast());
        p.window(PAGE);
        p.heading(28.0, 58.0, &t.title, 34);
        let mut from = 300.0;
        if !data.after_title.is_empty() {
            let after = t.after.replace("{title}", &data.after_title.to_lowercase());
            p.text(from, 54.0, &after, 15, FAINT);
            from += width(&p.body, &after, 19) + 20.0;
        }
        let tally = format!("{}    {}", self.tally(&data), data.stats);
        let wide = width(&p.body, &tally, 20);
        p.text(1252.0 - wide, 54.0, &tally, 16, FAINT);
        if 1252.0 - wide - 20.0 > from + 40.0 {
            p.rule(from, 48.0, 1252.0 - wide - 20.0 - from);
        }
        p.outline(VIEW.grow(2.0), LINE);

        // ---- what is chosen
        let pick = self.pick;
        let known = data.seen[pick as usize];
        let spot = data.spots.iter().find(|s| s.at == pick && s.known);
        let camp = pick == m.camp();
        let (ground, lie) = t.ground[&m.ground(pick).key].clone();
        let (name, kind, text) = if camp {
            let kind = if pick == data.here { &t.here } else { "" };
            (data.camp.clone(), kind.to_string(), t.camp_note.clone())
        } else if pick == m.village() {
            let kind = if pick == data.here {
                &t.here
            } else {
                &t.on_road
            };
            (t.village.clone(), kind.clone(), t.village_note.clone())
        } else if let Some(s) = spot {
            (s.name.clone(), s.kind.clone(), s.note.clone())
        } else if let Some((_, tomb, been)) = data.tombs.iter().find(|(h, ..)| *h == pick) {
            let (tomb, w) = (tomb.words(), dungeon_core::wayside::words());
            let been = if *been { &w.been } else { "" };
            let note = format!("{} {been}", tomb.note);
            (
                tomb.name.clone(),
                format!("{}, {}", w.kind, ground.to_lowercase()),
                note.trim_end().to_string(),
            )
        } else if let Some((_, place, been)) = data.landmarks.iter().find(|(h, ..)| *h == pick) {
            let w = place.words();
            let been = if *been {
                &dungeon_core::landmarks::words().been
            } else {
                ""
            };
            (
                w.name.clone(),
                format!("{}, {}", w.kind, ground.to_lowercase()),
                format!("{} {been}", w.note).trim_end().to_string(),
            )
        } else if let Some((_, house, been, taken)) = data.houses.iter().find(|(h, ..)| *h == pick)
        {
            let (house, w) = (house.words(), dungeon_core::delves::words());
            let been = match (taken, been) {
                (true, _) => &w.taken,
                (_, true) => &w.been,
                _ => "",
            };
            (
                house.name.clone(),
                format!("{}, {}", w.kind, ground.to_lowercase()),
                format!("{} {been}", house.note).trim_end().to_string(),
            )
        } else if let Some((_, home, _)) = data.homes.iter().find(|(h, ..)| *h == pick) {
            let w = home.words();
            let kind = format!("{}, {}", w.kind, ground.to_lowercase());
            let place = crate::inventory_ui::capitalised(w.place.clone());
            (place, kind, w.note().to_string())
        } else if !known {
            (ground, t.unknown.clone(), t.unknown_note.clone())
        } else {
            let kind = if m.on_road(pick) {
                &t.on_road
            } else if pick == data.here {
                &t.here
            } else {
                &t.wild
            };
            let lone = data.cairns.iter().any(|(h, _)| *h == pick);
            let text = if lone { t.cairns_note.clone() } else { lie };
            (ground, kind.clone(), text)
        };
        self.draw_name(&p, &name);
        p.text(SIDE.position.x, 118.0, &kind, 14, FAINT);
        self.draw_picture(&mut p, &game, &data, known);
        p.paragraph(
            rect(SIDE.position.x, 282.0, SIDE.size.x, 84.0),
            &text,
            15,
            INK,
        );
        // A place with a long story of its own needs the room for it.
        let told = p.body.get_multiline_string_size_ex(&text);
        let told = told.width(SIDE.size.x).font_size(19).done().y;
        if known && !camp && spot.is_none() && pick != m.village() && told < 46.0 {
            if let Some(line) = t.yields.get(&m.ground(pick).key) {
                let area = rect(SIDE.position.x, 330.0, SIDE.size.x, 42.0);
                p.paragraph(area, line, 14, FAINT);
            }
        }
        let night = data.phase == DayPhase::Night;
        let risk = match m.risk(pick, night) {
            _ if !known => "?".to_string(),
            0 => t.none.clone(),
            n => format!("{n}%"),
        };
        let mut facts = vec![(
            &t.cross,
            m.turns(pick)
                .map(|t| t * data.pace[pick as usize] as u64 / 100)
                .map_or(t.no_boat.clone(), dungeon_core::road::duration),
        )];
        if m.turns(pick).is_some() {
            facts.push((if night { &t.by_night } else { &t.by_day }, risk));
        }
        let way = data.way_to(pick).filter(|_| pick != data.here);
        if let Some(turns) = way {
            facts.push((&t.walk, dungeon_core::road::duration(turns)));
        }
        for (n, (what, how)) in facts.iter().enumerate() {
            let y = 384.0 + n as f32 * 20.0;
            p.text(SIDE.position.x, y, what, 14, FAINT);
            p.text(SIDE.end().x - width(&p.body, how, 18), y, how, 14, GOLD);
        }

        // ---- what can be done about it
        if self.walking() {
            p.text(SIDE.position.x, 466.0, &t.walking, 15, FAINT);
        } else {
            if let Some(label) = self.first_action(&data) {
                p.button(FIRST_BUTTON, &label, 20, data.held.is_empty());
            }
            if self.can_rest() {
                p.button(SECOND_BUTTON, &t.rest, 14, false);
                if let Some((label, can)) = &data.herbs {
                    let ink = if *can { INK } else { FAINT };
                    p.c.draw_rect(THIRD_BUTTON, RAISED);
                    p.outline(THIRD_BUTTON, LINE);
                    p.center(THIRD_BUTTON, label, 14, ink);
                }
            }
        }
        p.rule(SIDE.position.x, 530.0, SIDE.size.x);
        let mut y = 552.0;
        let found = data.finds.iter().find(|(h, _)| *h == pick);
        if let Some((_, line)) = found.filter(|_| data.held.is_empty()) {
            p.text(SIDE.position.x, y, &t.found_here, 14, GOLD);
            y += 20.0;
            p.paragraph(rect(SIDE.position.x, y, SIDE.size.x, 58.0), line, 14, INK);
            let font = p.body.get_multiline_string_size_ex(line);
            y += font.width(SIDE.size.x).font_size(18).done().y + 8.0;
        }
        if data.held.is_empty() && !self.journal.is_empty() {
            p.text(SIDE.position.x, y, &t.journal, 14, GOLD);
            y += 20.0;
        }
        let lines: Vec<&String> = if data.held.is_empty() {
            self.journal.iter().rev().collect()
        } else {
            vec![&data.held]
        };
        for (n, line) in lines.into_iter().enumerate() {
            let high = p
                .body
                .get_multiline_string_size_ex(line)
                .width(SIDE.size.x)
                .font_size(18)
                .done()
                .y;
            if y > 640.0 {
                break;
            }
            let area = rect(SIDE.position.x, y, SIDE.size.x, (642.0 - y).max(18.0));
            p.paragraph(area, line, 14, if n == 0 { INK } else { FAINT });
            y += high + 4.0;
        }
        p.rule(28.0, 662.0, 1224.0);
        let keys = match (data.abroad, data.beasts) {
            (true, true) => &t.keys_mounted,
            (true, false) => &t.keys_abroad,
            _ => &t.keys,
        };
        p.text(28.0, 690.0, keys, 15, FAINT);
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            let at = motion.get_position();
            let held = motion.get_button_mask().is_set(MouseButtonMask::LEFT);
            if let (Some((from, look, far)), true) = (&mut self.drag, held) {
                *far = far.max((at - *from).length());
                if *far > 5.0 {
                    self.glide = None;
                    self.look = held_in(Look {
                        at: look.at - (at - *from) / look.zoom,
                        zoom: look.zoom,
                    });
                    self.redraw();
                }
                return;
            }
            let hover = self.under(at);
            if hover != self.hover {
                self.hover = hover;
                self.redraw();
            }
            return;
        }
        let Ok(button) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        let at = button.get_position();
        match (button.get_button_index(), button.is_pressed()) {
            (MouseButton::WHEEL_UP, true) => self.zoom_at(1, at),
            (MouseButton::WHEEL_DOWN, true) => self.zoom_at(-1, at),
            (MouseButton::LEFT, true) => {
                if let Some(n) = ZOOMS.iter().position(|b| b.contains_point(at)) {
                    match n {
                        0 => self.zoom_at(1, VIEW.center()),
                        1 => self.zoom_at(-1, VIEW.center()),
                        _ => self.whole_map(),
                    }
                } else if self.walking() {
                    self.stop();
                } else if FIRST_BUTTON.contains_point(at) {
                    self.ask("region_walk");
                } else if SECOND_BUTTON.contains_point(at) && self.can_rest() {
                    self.ask("country_rest");
                } else if THIRD_BUTTON.contains_point(at) && self.can_rest() {
                    self.ask("country_forage");
                } else if VIEW.contains_point(at) {
                    if button.is_double_click() {
                        if self.under(at) == Some(self.pick) {
                            self.ask("region_walk");
                        }
                    } else {
                        self.drag = Some((at, self.look, 0.0));
                    }
                }
            }
            (MouseButton::LEFT, false) => {
                let still = self.drag.take().is_some_and(|(_, _, far)| far <= 5.0);
                if let Some(h) = self.under(at).filter(|_| still) {
                    self.choose(h);
                }
            }
            _ => {}
        }
    }
}

#[godot_api]
impl RegionUi {
    /// The land in its window: called by the window when it draws.
    #[func]
    fn draw_land(&mut self) {
        let (Some(data), Some(window), Some(game)) =
            (&self.data, self.window.clone(), self.game.clone())
        else {
            return;
        };
        let game = game.bind();
        let m = country::map();
        let look = self.look;
        let z = look.zoom;
        let on = |p: Vector2| ((p - look.at) * z + VIEW.size / 2.0).round();
        let sheet = |name: &str| game.art.sheet(name);
        let mut p = Page::overlay(self.to_gd().upcast());
        p.c = window.upcast::<CanvasItem>();
        let title = self
            .base()
            .get_theme_font_ex("title")
            .theme_type("Control")
            .done()
            .unwrap();
        let all = Rect2::new(on(Vector2::ZERO), LAND * z);
        p.c.draw_rect(
            rect(0.0, 0.0, VIEW.size.x, VIEW.size.y),
            crate::front::PANEL,
        );
        if let Some(land) = sheet("country/land") {
            p.c.draw_texture_rect(&land, all, false);
        }
        let near = Rect2::new(Vector2::ZERO, VIEW.size).grow(60.0 * z);
        let seen: Vec<Hex> = m
            .hexes()
            .filter(|h| near.contains_point(on(middle(*h))))
            .collect();
        for h in seen.iter().filter(|h| !data.seen[**h as usize]) {
            let shape = corners(on(middle(*h)), z, 0.0);
            p.c.draw_colored_polygon(&shape, Color::from_rgba8(12, 15, 16, 97));
        }
        for (way, walked) in &self.trails {
            trail(&mut p.c, &on, z, way, *walked);
        }
        if let Some(marks) = sheet("country/marks") {
            let tomb_sheet = sheet("country/tombs");
            let place_sheet = sheet("country/landmarks");
            let house_sheet = sheet("country/houses");
            let home_sheet = sheet("country/homes");
            let camp = (m.camp(), camp_mark(data.after, data.fenced), true);
            let village = (m.village(), VILLAGE, true);
            let fields = data.spots.iter().filter(|s| s.known);
            let lone = data
                .cairns
                .iter()
                .map(|(h, n)| (*h, LONE - 1 + *n as usize, true));
            let tombs = data
                .tombs
                .iter()
                .map(|(h, tomb, been)| (*h, TOMBS + *tomb as usize, *been));
            let places = data
                .landmarks
                .iter()
                .map(|(h, place, been)| (*h, LANDMARKS + *place as usize, *been));
            let houses = data
                .houses
                .iter()
                .map(|(h, house, been, _)| (*h, HOUSES + *house as usize, *been));
            let homes = data
                .homes
                .iter()
                .map(|(h, home, been)| (*h, HOMES + *home as usize, *been));
            for (h, mark, walked) in fields
                .map(|s| (s.at, s.mark, s.visited))
                .chain(lone)
                .chain(tombs)
                .chain(places)
                .chain(houses)
                .chain(homes)
                .chain([camp, village])
            {
                let to = Rect2::new(on(middle(h) - Vector2::new(48.0, 48.0)), MARK * z);
                let shade = if walked { 1.0 } else { 0.72 };
                let on_sheet = match mark {
                    HOMES.. => home_sheet.as_ref(),
                    HOUSES.. => house_sheet.as_ref(),
                    LANDMARKS.. => place_sheet.as_ref(),
                    TOMBS.. => tomb_sheet.as_ref(),
                    _ => Some(&marks),
                };
                let Some(marks) = on_sheet else {
                    continue;
                };
                p.c.draw_texture_rect_region_ex(marks, to, frame_of(mark))
                    .modulate(Color::from_rgb(shade, shade, shade))
                    .done();
            }
        }
        let net = Color::from_rgba8(10, 12, 8, 128);
        for h in &seen {
            // Three sides each: the others belong to its neighbours.
            let shape = corners(on(middle(*h)), z, 0.0);
            let half = PackedVector2Array::from(&shape.as_slice()[..4]);
            p.c.draw_polyline_ex(&half, net)
                .width(if z < 0.7 { 1.0 } else { 1.5 })
                .done();
        }
        let dim = match data.phase {
            DayPhase::Night => Some(Color::from_rgba8(8, 12, 44, 107)),
            DayPhase::Dusk => Some(Color::from_rgba8(130, 60, 20, 31)),
            _ => None,
        };
        for colour in dim.into_iter().chain(self.sky(data)) {
            p.c.draw_rect(all, colour);
        }
        if z <= 1.6 {
            for l in &m.labels {
                let small = matches!(l.kind, LabelKind::Water | LabelKind::Road);
                if !small || z >= 0.7 {
                    let words = &country::words().labels[&l.key];
                    along(&mut p.c, &title, &capitalised(words), l, &on, z);
                }
            }
        }
        self.omens(&mut p.c, data, &on);

        // ---- the choice, and the way to it
        if let Some(h) = self.hover.filter(|h| *h != self.pick) {
            p.c.draw_polyline_ex(
                &corners(on(middle(h)), z, 3.0),
                Color::from_rgba8(255, 236, 185, 166),
            )
            .width(2.0)
            .done();
        }
        let way: Vec<Hex> = if self.walking() {
            self.way.iter().copied().collect()
        } else {
            m.route(data.here, self.pick).map_or(Vec::new(), |r| r.0)
        };
        let mut from = middle(data.here);
        for h in &way {
            let to = middle(*h);
            for j in 1..=4 {
                let at = on(from + (to - from) * (j as f32 / 4.0));
                let (edge, body, size) = if j == 4 {
                    (GOLD, SELECTED, 6.0)
                } else {
                    (DARK, GOLD, 4.0)
                };
                p.jewel(at, size + 1.5, edge);
                p.jewel(at, size, body);
            }
            from = to;
        }
        let shape = corners(on(middle(self.pick)), z, 2.0);
        p.c.draw_polyline_ex(&shape, DARK).width(6.0).done();
        p.c.draw_polyline_ex(&shape, GOLD).width(3.0).done();

        // ---- names of the places
        let tombs = data
            .tombs
            .iter()
            .map(|(h, tomb, _)| (*h, &tomb.words().name));
        let places = data
            .landmarks
            .iter()
            .map(|(h, place, _)| (*h, &place.words().name));
        let houses = data
            .houses
            .iter()
            .map(|(h, house, ..)| (*h, &house.words().name));
        let homes = data
            .homes
            .iter()
            .map(|(h, home, _)| (*h, &home.words().place));
        let fields = data.spots.iter().filter(|s| s.known);
        let fields = fields.map(|s| (s.at, &s.name));
        for (h, name) in fields.chain(tombs).chain(places).chain(houses).chain(homes) {
            if z >= 0.6 || h == self.pick || Some(h) == self.hover {
                let px = (20.0 * z).clamp(16.0, 25.0) as i32;
                let at = on(middle(h) + Vector2::new(0.0, 40.0)) + Vector2::new(0.0, 8.0);
                let ink = if h == self.pick { GOLD } else { INK };
                caption(&mut p.c, &p.body, at, &capitalised(name), px, ink);
            }
        }
        let village = m.village();
        if z >= 0.6 || village == self.pick || Some(village) == self.hover {
            let px = (20.0 * z).clamp(16.0, 25.0) as i32;
            let at = on(middle(village) + Vector2::new(0.0, 40.0)) + Vector2::new(0.0, 8.0);
            let ink = if village == self.pick { GOLD } else { INK };
            caption(&mut p.c, &p.body, at, &country::words().village, px, ink);
        }
        let at = on(middle(m.camp()) + Vector2::new(0.0, 44.0)) + Vector2::new(0.0, 10.0);
        caption(
            &mut p.c,
            &title,
            at,
            &data.camp,
            (24.0 * z).clamp(20.0, 30.0) as i32,
            GOLD,
        );
        self.pin(&mut p, on(self.stands(data)), z, &game.art, &data.face);
        rose(&mut p, Vector2::new(60.0, VIEW.size.y - 60.0));
        for (area, label) in ZOOMS.iter().zip(["+", "-", &country::words().whole]) {
            let area = Rect2::new(area.position - VIEW.position, area.size);
            p.c.draw_rect(area, RAISED);
            p.outline(area, LINE);
            p.center(area, label, 14, INK);
        }
    }
}

impl RegionUi {
    fn redraw(&mut self) {
        self.base_mut().queue_redraw();
        // Whole pixels stay sharp; from far off they are blended.
        let smooth = self.look.zoom < 1.0 || self.look.zoom.fract() > 0.01;
        if let Some(window) = &mut self.window {
            window.set_texture_filter(if smooth {
                TextureFilter::LINEAR_WITH_MIPMAPS
            } else {
                TextureFilter::NEAREST
            });
            window.queue_redraw();
        }
    }

    fn ask(&mut self, what: &str) {
        if let Some(mut game) = self.game.clone() {
            game.call_deferred(what, &[]);
        }
    }

    /// The hexagon under a point of the page, inside the window.
    fn under(&self, at: Vector2) -> Option<Hex> {
        if !VIEW.contains_point(at) || ZOOMS.iter().any(|b| b.contains_point(at)) {
            return None;
        }
        let p = (at - VIEW.position - VIEW.size / 2.0) / self.look.zoom + self.look.at;
        hex_at(country::map(), p)
    }

    /// Where the looter stands on the picture, a stretch half walked.
    fn stands(&self, data: &RegionData) -> Vector2 {
        let from = middle(data.here);
        match self.way.front() {
            Some(to) => from + (middle(*to) - from) * self.along,
            None => from,
        }
    }

    /// Keeps the looter off the edges of the window.
    fn follow(&mut self) {
        let Some(data) = &self.data else { return };
        let at = self.stands(data);
        let room = VIEW.size / self.look.zoom * 0.25;
        let mut look = self.look;
        look.at.x = look.at.x.clamp(at.x - room.x, at.x + room.x);
        look.at.y = look.at.y.clamp(at.y - room.y, at.y + room.y);
        self.look = held_in(look);
    }

    fn glide_to(&mut self, at: Vector2, zoom: f32) {
        self.glide = Some((self.look, held_in(Look { at, zoom }), 0.0));
    }

    /// One step closer or farther, about a point of the page.
    fn zoom_at(&mut self, by: i32, about: Vector2) {
        let steps = zooms();
        let now = steps
            .iter()
            .position(|z| *z >= self.look.zoom - 0.01)
            .unwrap_or(steps.len() - 1) as i32;
        let zoom = steps[(now + by).clamp(0, steps.len() as i32 - 1) as usize];
        let off = about - VIEW.center();
        let at = off / self.look.zoom + self.look.at;
        self.glide = None;
        self.look = held_in(Look {
            at: at - off / zoom,
            zoom,
        });
        self.redraw();
    }

    pub(crate) fn zoom_by(&mut self, by: i32) {
        self.zoom_at(by, VIEW.center());
    }

    /// The whole country, or back to where the looter stands.
    pub(crate) fn whole_map(&mut self) {
        if self.look.zoom > whole() * 1.01 {
            self.glide_to(LAND / 2.0, whole());
        } else if let Some(data) = &self.data {
            let at = self.stands(data);
            self.glide_to(at, 1.0);
        }
    }

    fn choose(&mut self, h: Hex) {
        self.pick = h;
        // Bring it into the window if it lies outside or at the edge.
        let at = (middle(h) - self.look.at) * self.look.zoom + VIEW.size / 2.0;
        let edge = 40.0 * self.look.zoom.min(1.0);
        if !Rect2::new(Vector2::ZERO, VIEW.size)
            .grow(-edge)
            .contains_point(at)
        {
            self.glide_to(middle(h), self.look.zoom);
        }
        self.redraw();
    }

    /// The hexagon beside the chosen one, by an arrow.
    pub(crate) fn step(&mut self, key: Key) {
        let m = country::map();
        let (q, r) = m.place(self.pick);
        let (dq, dr) = match key {
            Key::LEFT | Key::KP_4 => (-1, 0),
            Key::RIGHT | Key::KP_6 => (1, 0),
            Key::UP | Key::KP_8 => (0, -1),
            _ => (0, 1),
        };
        let (q, r) = (q + dq, r + dr);
        if (0..m.width() as i32).contains(&q) && (0..m.height() as i32).contains(&r) {
            self.choose(m.hex((q as u16, r as u16)));
        }
    }

    /// The next known field by its place in the region, or the one before.
    pub(crate) fn cycle(&mut self, by: i32) {
        let Some(data) = &self.data else { return };
        let known: Vec<Hex> = data
            .spots
            .iter()
            .filter(|s| s.known)
            .map(|s| s.at)
            .collect();
        if known.is_empty() {
            return;
        }
        let next = match known.iter().position(|h| *h == self.pick) {
            Some(at) => (at as i32 + by).rem_euclid(known.len() as i32) as usize,
            None => 0,
        };
        self.choose(known[next]);
    }

    pub(crate) fn picked(&self) -> Hex {
        self.pick
    }

    /// Opens on where the looter stands. In camp the field in hand is
    /// chosen, and out of one the camp.
    pub(crate) fn show(&mut self, data: RegionData) {
        self.way.clear();
        self.asked = false;
        self.drag = None;
        self.hover = None;
        self.journal.clear();
        let camp = country::map().camp();
        self.pick = if data.here == camp {
            data.spots.iter().find(|s| s.here).map_or(camp, |s| s.at)
        } else {
            camp
        };
        self.glide = None;
        self.look = held_in(Look {
            at: middle(data.here),
            zoom: 1.0,
        });
        self.update(data);
    }

    /// Chooses the hexagon the looter stands on.
    pub(crate) fn choose_here(&mut self) {
        if let Some(data) = &self.data {
            self.pick = data.here;
            self.redraw();
        }
    }

    /// The country as the rules have it now.
    pub(crate) fn update(&mut self, data: RegionData) {
        let m = country::map();
        self.trails = data
            .spots
            .iter()
            .filter(|s| s.known)
            .filter_map(|s| Some((m.route(m.camp(), s.at)?.0, s.visited)))
            .collect();
        self.data = Some(data);
        self.redraw();
    }

    pub(crate) fn note(&mut self, line: &str) {
        self.journal.push(line.to_string());
        if self.journal.len() > 12 {
            self.journal.remove(0);
        }
        self.redraw();
    }

    pub(crate) fn walking(&self) -> bool {
        !self.way.is_empty()
    }

    pub(crate) fn walk(&mut self, way: Vec<Hex>) {
        self.way = way.into();
        self.along = 0.0;
        self.asked = false;
        if self.look.zoom > 1.5 {
            let at = self.data.as_ref().map_or(LAND / 2.0, |d| middle(d.here));
            self.glide_to(at, 1.0);
        }
        self.redraw();
    }

    /// The stretch is behind the looter, and they go on with the next.
    pub(crate) fn walked(&mut self) {
        self.way.pop_front();
        self.along = 0.0;
        self.asked = false;
        self.redraw();
    }

    /// Stands still where the looter is.
    pub(crate) fn halt(&mut self) {
        self.way.clear();
        self.along = 0.0;
        self.asked = false;
        self.redraw();
    }

    /// Stops at the end of the stretch in hand.
    pub(crate) fn stop(&mut self) {
        self.way.truncate(1);
    }

    /// Moves the looter clear of the page of an encounter.
    pub(crate) fn lift(&mut self) {
        if let Some(data) = &self.data {
            let at = middle(data.here);
            let zoom = self.look.zoom.max(0.75);
            let down = VIEW.size.y * 0.28 / zoom;
            self.glide_to(at + Vector2::new(0.0, down), zoom);
        }
    }

    /// The looter stands still out there: they can sleep, or look for
    /// herbs, whatever hexagon is chosen.
    pub(crate) fn stands_still(&self) -> bool {
        self.data.as_ref().is_some_and(|d| d.abroad) && !self.walking()
    }

    fn can_rest(&self) -> bool {
        self.data
            .as_ref()
            .is_some_and(|d| d.abroad && self.pick == d.here)
            && !self.walking()
    }

    /// What Enter does now, in words.
    fn first_action(&self, data: &RegionData) -> Option<String> {
        let (m, t) = (country::map(), country::words());
        if self.pick != data.here {
            let turns = data.way_to(self.pick)?;
            let time = dungeon_core::road::duration(turns);
            Some(t.travel.replace("{duration}", &time))
        } else if !data.abroad {
            None
        } else if self.pick == m.camp() {
            Some(t.enter_camp.clone())
        } else if self.pick == m.village() {
            data.ground.then(|| t.enter_village.clone())
        } else {
            data.spots
                .iter()
                .any(|s| s.at == self.pick && s.known)
                .then(|| t.enter_field.clone())
                .or_else(|| data.ground.then(|| t.look.clone()))
        }
    }

    fn tally(&self, data: &RegionData) -> String {
        let known = data.spots.iter().filter(|s| s.known).count();
        country::words()
            .known
            .replace("{known}", &known.to_string())
            .replace("{all}", &data.spots.len().to_string())
    }

    /// What the map shows: for the test scripts.
    pub(crate) fn line(&self) -> String {
        let Some(data) = &self.data else {
            return "nothing".into();
        };
        let known = data.spots.iter().filter(|s| s.known).count();
        let (q, r) = country::map().place(self.pick);
        let chosen = data
            .spots
            .iter()
            .find(|s| s.at == self.pick && s.known)
            .map_or(format!("hexagon {q},{r}"), |s| {
                format!("{} note {}", s.name, s.note)
            });
        format!(
            "known {known} of {} tombs {} landmarks {} houses {} homes {} walking {} zoom {:.2} chosen {chosen}",
            data.spots.len(),
            data.tombs.len(),
            data.landmarks.len(),
            data.houses.len(),
            data.homes.len(),
            self.walking(),
            self.look.zoom,
        )
    }

    fn draw_name(&self, p: &Page, name: &str) {
        // A long name is set smaller.
        let title = self
            .base()
            .get_theme_font_ex("title")
            .theme_type("Control")
            .done()
            .unwrap();
        let mut px = 33;
        while px > 21 && width(&title, name, px) > SIDE.size.x {
            px -= 1;
        }
        p.heading(SIDE.position.x, 98.0, name, px - 2);
    }

    /// The chosen hexagon close by, at twice its size.
    fn draw_picture(&self, p: &mut Page, game: &Game, data: &RegionData, known: bool) {
        let size = PICTURE.size / 2.0;
        let at = middle(self.pick) - size / 2.0;
        let corner = Vector2::new(
            at.x.clamp(0.0, LAND.x - size.x),
            at.y.clamp(0.0, LAND.y - size.y),
        )
        .round();
        if let Some(land) = game.art.sheet("country/land") {
            p.c.draw_texture_rect_region(&land, PICTURE, Rect2::new(corner, size));
        }
        let camp = self.pick == country::map().camp();
        let mark = if camp {
            Some(camp_mark(data.after, data.fenced))
        } else if self.pick == country::map().village() {
            Some(VILLAGE)
        } else {
            data.spots
                .iter()
                .find(|s| s.at == self.pick && s.known)
                .map(|s| s.mark)
                .or_else(|| {
                    let (_, n) = data.cairns.iter().find(|(h, _)| *h == self.pick)?;
                    Some(LONE - 1 + *n as usize)
                })
                .or_else(|| {
                    let (_, tomb, _) = data.tombs.iter().find(|(h, ..)| *h == self.pick)?;
                    Some(TOMBS + *tomb as usize)
                })
                .or_else(|| {
                    let (_, place, _) = data.landmarks.iter().find(|(h, ..)| *h == self.pick)?;
                    Some(LANDMARKS + *place as usize)
                })
                .or_else(|| {
                    let (_, house, ..) = data.houses.iter().find(|(h, ..)| *h == self.pick)?;
                    Some(HOUSES + *house as usize)
                })
                .or_else(|| {
                    let (_, home, _) = data.homes.iter().find(|(h, ..)| *h == self.pick)?;
                    Some(HOMES + *home as usize)
                })
        };
        let sheet = match mark {
            Some(HOMES..) => "country/homes",
            Some(HOUSES..) => "country/houses",
            Some(LANDMARKS..) => "country/landmarks",
            Some(TOMBS..) => "country/tombs",
            _ => "country/marks",
        };
        if let (Some(mark), Some(marks)) = (mark, game.art.sheet(sheet)) {
            // Only what of the mark falls inside the picture.
            let from = middle(self.pick) - Vector2::new(48.0, 48.0);
            let frame = Rect2::new(from, MARK);
            if let Some(part) = frame.intersect(Rect2::new(corner, size)) {
                let source = Rect2::new(frame_of(mark).position + part.position - from, part.size);
                let to = PICTURE.position + (part.position - corner) * 2.0;
                p.c.draw_texture_rect_region(&marks, Rect2::new(to, part.size * 2.0), source);
            }
        }
        if !known {
            p.c.draw_rect(PICTURE, Color::from_rgba8(10, 12, 12, 170));
        }
        p.outline(PICTURE, GOLD);
    }

    /// The colour the ending has left over the country.
    fn sky(&self, data: &RegionData) -> Option<Color> {
        match data.after {
            Some("quiet_moor") => Some(Color::from_rgba8(255, 220, 130, 16)),
            Some("two_queens") => Some(Color::from_rgba8(120, 20, 40, 44)),
            Some("new_serpent") => Some(Color::from_rgba8(20, 30, 70, 52)),
            _ => None,
        }
    }

    /// And what hangs in it.
    fn omens(&self, c: &mut Gd<CanvasItem>, data: &RegionData, on: &dyn Fn(Vector2) -> Vector2) {
        match data.after {
            Some("quiet_moor") => {
                let sun = Vector2::new(70.0, 60.0);
                c.draw_circle(sun, 30.0, Color::from_rgba(1.0, 0.85, 0.47, 0.25));
                c.draw_circle(sun, 18.0, Color::from_rgba(1.0, 0.94, 0.68, 0.8));
            }
            Some("two_queens") => {
                let moon = Vector2::new(VIEW.size.x - 80.0, 64.0);
                c.draw_circle(moon, 32.0, Color::from_rgba(0.47, 0.13, 0.2, 0.5));
                c.draw_circle(moon, 22.0, Color::from_rgba(0.7, 0.2, 0.19, 0.9));
            }
            Some("new_serpent") => {
                // One red eye open over the deep field.
                if let Some(deep) = data.spots.iter().find(|s| s.deep && s.known) {
                    let eye = on(middle(deep.at) - Vector2::new(0.0, 58.0));
                    let beat = 0.8 + 0.2 * (self.glow * 2.0).sin();
                    let lid: Vec<Vector2> = (0..24)
                        .map(|i| {
                            let a = std::f32::consts::TAU * i as f32 / 24.0;
                            eye + Vector2::new(a.cos() * 26.0, a.sin() * 9.0) * beat
                        })
                        .collect();
                    c.draw_colored_polygon(
                        &PackedVector2Array::from(&lid[..]),
                        Color::from_rgba(0.87, 0.34, 0.19, 0.9),
                    );
                    c.draw_circle(eye, 4.5 * beat, Color::from_rgba(1.0, 0.95, 0.69, 1.0));
                }
            }
            _ => {}
        }
    }

    /// The looter: their face on a pin.
    fn pin(&self, p: &mut Page, at: Vector2, zoom: f32, art: &Art, face: &str) {
        let at = at - Vector2::new(0.0, 8.0 * zoom);
        let size = if zoom < 0.7 {
            28.0
        } else {
            (36.0 * zoom.max(1.0)).min(54.0).round()
        };
        let foot = |grow: f32| {
            PackedVector2Array::from(&[
                at + Vector2::new(0.0, grow),
                at + Vector2::new(-8.0 - grow, -11.0 - grow),
                at + Vector2::new(8.0 + grow, -11.0 - grow),
            ])
        };
        p.c.draw_colored_polygon(&foot(2.0), DARK);
        let area = rect(at.x - size / 2.0, at.y - size - 11.0, size, size);
        p.c.draw_rect(area.grow(5.0), DARK);
        p.c.draw_rect(area.grow(3.0), GOLD);
        p.c.draw_colored_polygon(&foot(0.0), GOLD);
        p.c.draw_rect(area, Color::from_rgba8(63, 18, 38, 255));
        art.portrait(&mut p.c, face, area);
    }
}

/// The same camp on the map and in the enlarged view beside it.
fn camp_mark(after: Option<&str>, fenced: bool) -> usize {
    match (after, fenced) {
        (Some("last_of_the_line"), _) => TOWN,
        (_, true) => FENCED,
        _ => 0,
    }
}

fn frame_of(mark: usize) -> Rect2 {
    let mark = mark % TOMBS;
    let (across, down) = (mark % MARKS_ACROSS, mark / MARKS_ACROSS);
    Rect2::new(Vector2::new(across as f32, down as f32) * MARK, MARK)
}

fn width(font: &Gd<Font>, s: &str, px: i32) -> f32 {
    font.get_string_size_ex(s).font_size(px).done().x
}

/// A trodden way from the camp: close dots where the looter has walked
/// it, far ones where they have only been told of it.
fn trail(
    c: &mut Gd<CanvasItem>,
    on: &dyn Fn(Vector2) -> Vector2,
    zoom: f32,
    way: &[Hex],
    walked: bool,
) {
    let mut from = middle(country::map().camp());
    let (dots, colour) = if walked {
        (10, Color::from_rgba8(46, 34, 20, 235))
    } else {
        (5, Color::from_rgba8(46, 34, 20, 150))
    };
    for h in way {
        let to = middle(*h);
        for i in 0..dots {
            let at = on(from + (to - from) * (i as f32 / dots as f32));
            c.draw_circle(at, (1.8 * zoom).clamp(1.0, 3.0), colour);
        }
        from = to;
    }
}

fn caption(c: &mut Gd<CanvasItem>, font: &Gd<Font>, at: Vector2, s: &str, px: i32, ink: Color) {
    let at = (at - Vector2::new(width(font, s, px) / 2.0, 0.0)).round();
    c.draw_string_outline_ex(font, at, s)
        .font_size(px)
        .size(6)
        .modulate(Color::from_rgba8(12, 12, 9, 235))
        .done();
    c.draw_string_ex(font, at, s)
        .font_size(px)
        .modulate(ink)
        .done();
}

/// A name set along the land: its letters spread evenly on a curve.
fn along(
    c: &mut Gd<CanvasItem>,
    font: &Gd<Font>,
    words: &str,
    label: &country::Label,
    on: &dyn Fn(Vector2) -> Vector2,
    zoom: f32,
) {
    let grown = zoom.clamp(0.62, 1.5);
    let px = ((label.size as f32 * grown * 0.88) as i32).max(14);
    let [a, b, e] = label.at.map(|(x, y)| Vector2::new(x, y));
    let mut curve = Vec::with_capacity(61);
    let mut long = 0.0;
    for i in 0..=60 {
        let t = i as f32 / 60.0;
        let u = 1.0 - t;
        let p = on(a * (u * u) + b * (2.0 * u * t) + e * (t * t));
        if let Some((last, _)) = curve.last() {
            long += (p - *last).length();
        }
        curve.push((p, long));
    }
    let letters: Vec<String> = words.chars().map(|l| l.to_string()).collect();
    let wide: Vec<f32> = letters.iter().map(|l| width(font, l, px)).collect();
    let all: f32 = wide.iter().sum();
    let gaps = (letters.len().max(2) - 1) as f32;
    let gap = ((long - all) / gaps).clamp(0.0, px as f32 * 0.7);
    let mut from = (long - all - gap * gaps) / 2.0;
    let ink = match label.kind {
        LabelKind::Water => Color::from_rgba8(207, 230, 222, 255),
        LabelKind::Road => Color::from_rgba8(230, 192, 140, 255),
        LabelKind::Region => Color::from_rgba(INK.r, INK.g, INK.b, 0.66),
        LabelKind::Land => Color::from_rgba(INK.r, INK.g, INK.b, 0.95),
    };
    let edge = Color::from_rgba(0.055, 0.06, 0.04, 0.85 * ink.a);
    let placed: Vec<(Vector2, f32)> = wide
        .iter()
        .map(|w| {
            let mark = from + w / 2.0;
            from += w + gap;
            let i = curve.partition_point(|(_, l)| *l < mark).clamp(1, 60);
            let ((p, l0), (q, l1)) = (curve[i - 1], curve[i]);
            let t = (mark - l0) / (l1 - l0).max(0.01);
            (p + (q - p) * t, (q - p).angle())
        })
        .collect();
    for outline in [true, false] {
        for ((letter, w), (at, turn)) in letters.iter().zip(&wide).zip(&placed) {
            c.draw_set_transform_ex(*at).rotation(*turn).done();
            let foot = Vector2::new(-w / 2.0, px as f32 * 0.3);
            if outline {
                c.draw_string_outline_ex(font, foot, letter)
                    .font_size(px)
                    .size((px / 7).max(4))
                    .modulate(edge)
                    .done();
            } else {
                c.draw_string_ex(font, foot, letter)
                    .alignment(HorizontalAlignment::LEFT)
                    .font_size(px)
                    .modulate(ink)
                    .done();
            }
        }
    }
    c.draw_set_transform_ex(Vector2::ZERO).done();
}

/// The compass in the corner.
fn rose(p: &mut Page, at: Vector2) {
    let r = 42.0;
    p.c.draw_circle(at, r * 0.86, LINE);
    p.c.draw_circle(at, r * 0.86 - 2.0, Color::from_rgba8(10, 10, 10, 235));
    let mut blade = |turn: f32, long: f32, wide: f32, dark: Color, light: Color| {
        let tip = Vector2::new(0.0, -long).rotated(turn);
        for (side, colour) in [(1.0, dark), (-1.0, light)] {
            let edge = Vector2::new(side * wide, -wide).rotated(turn);
            let shape = PackedVector2Array::from(&[at + tip, at + edge, at]);
            p.c.draw_colored_polygon(&shape, colour);
        }
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    for i in 0..4 {
        blade(
            quarter * (i as f32 + 0.5),
            r * 0.7,
            r * 0.13,
            LINE,
            Color::from_rgba8(44, 69, 67, 255),
        );
    }
    for i in 0..4 {
        blade(
            quarter * i as f32,
            r,
            r * 0.17,
            Color::from_rgba8(125, 74, 36, 255),
            GOLD,
        );
    }
    p.jewel(at, 8.0, LIGHT);
    p.jewel(at, 6.0, SELECTED);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camp_keeps_its_palisade_until_it_becomes_a_town() {
        assert_eq!(camp_mark(None, false), 0);
        assert_eq!(camp_mark(None, true), FENCED);
        assert_eq!(camp_mark(Some("quiet_moor"), true), FENCED);
        assert_eq!(camp_mark(Some("last_of_the_line"), true), TOWN);
        assert_eq!(camp_mark(Some("last_of_the_line"), false), TOWN);
    }

    #[test]
    fn every_country_mark_fits_its_sheet() {
        let art = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot/art/country");
        for (name, first, count) in [
            ("marks", 0, FENCED + 1),
            ("tombs", TOMBS, Tomb::ALL.len()),
            ("landmarks", LANDMARKS, Landmark::ALL.len()),
            ("houses", HOUSES, Delve::ALL.len()),
            ("homes", HOMES, Home::ALL.len()),
        ] {
            let png = std::fs::read(art.join(format!("{name}.png"))).unwrap();
            let side = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap()) as f32;
            let sheet = Rect2::new(Vector2::ZERO, Vector2::new(side(16), side(20)));
            for i in 0..count {
                let frame = frame_of(first + i);
                assert!(sheet.encloses(frame), "{name} frame {i} outside {sheet:?}");
            }
        }
    }

    #[test]
    fn every_hexagon_is_found_under_its_own_middle_and_fits_the_picture() {
        let m = country::map();
        for h in m.hexes() {
            let at = middle(h);
            assert_eq!(hex_at(m, at), Some(h));
            assert_eq!(hex_at(m, at + Vector2::new(20.0, -25.0)), Some(h));
            assert!(at.x + HALF_WIDE <= LAND.x && at.y + HALF_HIGH <= LAND.y + 1.0);
        }
    }

    #[test]
    fn the_window_never_leaves_the_picture() {
        for zoom in zooms() {
            for at in [Vector2::ZERO, LAND, LAND / 2.0] {
                let look = held_in(Look { at, zoom });
                let half = VIEW.size / 2.0 / look.zoom;
                for (at, half, all) in [(look.at.x, half.x, LAND.x), (look.at.y, half.y, LAND.y)] {
                    assert!(
                        half * 2.0 >= all - 0.01 || (at - half >= -0.01 && at + half <= all + 0.01)
                    );
                }
            }
        }
    }
}
