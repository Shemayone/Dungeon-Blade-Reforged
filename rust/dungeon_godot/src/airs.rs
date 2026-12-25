//! What moves over the open country of itself: birds crossing, butterflies
//! on the flowers, midges on the bog, dragonflies by the water, fireflies in
//! the wood at night, bats, an owl, moths round a fire, its smoke, eyes that give
//! back its light, dew, leaves coming down, light on the water, fish that
//! rise to it and crows on the ploughland. None of it is in the rules.

use dungeon_core::flora::{LandSound, Under};
use dungeon_core::light::{turn_of_day, DAY_TURNS};
use dungeon_core::road::Weather;
use dungeon_core::{ActorKind, Dir8, GridPos, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

/// A pixel of the art on the screen's own scale.
const DOT: f32 = TILE / 32.0;
/// The rows of `surface/birds.png`.
const RAVEN: u32 = 0;
const KITE: u32 = 1;
const HERON: u32 = 2;
const GOOSE: u32 = 3;
const SMALL: u32 = 4;
const OWL: u32 = 5;
/// Its frames, and how far the shadow falls from the bird.
const WINGS: f32 = 48.0;
const SHADOW: Vector2 = Vector2::new(18.0, 86.0);
/// How many clouds of smoke there are over a fire at a time.
const PUFFS: i32 = 20;

/// The bounds of a view, in tiles.
type Bounds = (i32, i32, i32, i32);

/// Birds on their way over, from the first of them.
struct Flight {
    kind: u32,
    from: Vector2,
    /// Pixels a second.
    way: Vector2,
    start: f64,
    until: f64,
    /// Where each flies beside the first.
    flock: Vec<Vector2>,
}

#[derive(Default)]
pub(crate) struct Airs {
    flight: Option<Flight>,
    next: f64,
    dice: u32,
    /// What lives on the tiles in view, for the turn it was looked up in.
    lives: Vec<(Life, GridPos)>,
    /// How many animals look at the looter's light.
    eyes: usize,
    looked: Option<(u64, GridPos, Option<dungeon_core::country::Hex>)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Life {
    Butterfly,
    Midges,
    Dragonfly,
    Firefly,
    Leaf,
    /// Where the rain falls on water, and on the ground.
    Ripple,
    Splash,
    /// The light on running water, and the ring where a fish has risen.
    Glint,
    Rise,
    /// On ploughland, as long as nobody comes near.
    Crow,
    Bat,
    /// Round a fire of the looter's, and what goes up from it.
    Moths,
    Smoke,
    /// On the grass, until the sun is well up.
    Dew,
}

fn mix(a: i32, b: i32) -> u32 {
    let mut n = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0xC2B2_AE3D);
    n ^ (n >> 13)
}

/// A number from 0 to 1 out of a hash, a different one for each `n`.
fn part(hash: u32, n: u32) -> f32 {
    (mix(hash as i32, n as i32) >> 8) as f32 / 16_777_216.0
}

/// A spot on a tile, from its middle.
fn within(hash: u32) -> Vector2 {
    (Vector2::new(part(hash, 1), part(hash, 2)) - Vector2::splat(0.5)) * TILE
}

fn dot(c: &mut Gd<CanvasItem>, at: Vector2, wide: f32, tall: f32, color: Color) {
    let at = (at / DOT).floor() * DOT;
    c.draw_rect(Rect2::new(at, Vector2::new(wide * DOT, tall * DOT)), color);
}

impl Airs {
    fn roll(&mut self) -> f32 {
        self.dice = self.dice.wrapping_add(1);
        part(0x51ed, self.dice)
    }

    /// The next birds set out now.
    pub fn hurry(&mut self) {
        self.flight = None;
        self.next = 0.0;
    }

    /// What there is, for the test scripts.
    pub fn line(&self, t: f64) -> String {
        let over = self
            .flight
            .as_ref()
            .map(|f| f.from + f.way * (t - f.start) as f32);
        let flying = |owl| {
            let ours = self.flight.as_ref().filter(|f| (f.kind == OWL) == owl);
            ours.map_or(0, |f| f.flock.len())
        };
        let count = |life| self.lives.iter().filter(|(l, _)| *l == life).count();
        format!(
            "butterflies {} midges {} dragonflies {} fireflies {} bats {} moths {} smoke {} dew {} eyes {} leaves {} birds {} owls {} at {:?}",
            count(Life::Butterfly),
            count(Life::Midges),
            count(Life::Dragonfly),
            count(Life::Firefly),
            count(Life::Bat),
            count(Life::Moths),
            count(Life::Smoke),
            count(Life::Dew),
            self.eyes,
            count(Life::Leaf),
            flying(false),
            flying(true),
            over.map(|at| (at / TILE).floor()),
        )
    }

    /// Everything in the air over the open country, over the crowns.
    pub fn draw(&mut self, c: &mut Gd<CanvasItem>, art: &Art, world: &World, t: f64, view: Bounds) {
        let night = dungeon_core::light::daylight_left(world.turn()) == 0;
        let weather = world.weather_here();
        let dry = !matches!(weather, Some(Weather::Rain | Weather::Fog));
        let key = (world.turn(), world.player().pos, world.hexagon());
        if self.looked != Some(key) {
            self.looked = Some(key);
            self.look(world, view, night, dry);
        }
        let blown = if weather == Some(Weather::Wind) {
            2.2
        } else {
            1.0
        };
        for (life, at) in &self.lives {
            small(c, *life, *at, t as f32, blown);
        }
        let looking = world.eyes_in_the_dark();
        self.eyes = looking.len();
        for (at, kind) in looking {
            eyes(c, at, kind, t as f32);
        }
        // An owl has the sky to itself.
        if !dry
            || self
                .flight
                .as_ref()
                .is_some_and(|f| (f.kind == OWL) != night)
        {
            self.flight = None;
        }
        if dry {
            self.birds(c, art, world, t, view, night);
        }
    }

    /// Finds what lives on the tiles in view. A tile answers the same all
    /// day, so nothing jumps about while the looter walks past it.
    fn look(&mut self, world: &World, (x0, y0, x1, y1): Bounds, night: bool, dry: bool) {
        self.lives.clear();
        let day = (world.turn() / DAY_TURNS.max(1)) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let at = GridPos::new(0, x, y);
                let burns = |s: &dungeon_core::StructureId| world.fire_burns(*s);
                let cell = world.current_level().cell(x, y);
                if world.is_visible(at) && cell.is_some_and(|c| c.structures.iter().any(burns)) {
                    self.lives.push((Life::Smoke, at));
                    if night && dry {
                        self.lives.push((Life::Moths, at));
                    }
                }
                let odds = mix(x + day * 7919, y) % 100;
                if odds >= 30 || !world.is_visible(at) || world.covered(at) {
                    continue;
                }
                if let Some(life) = lives_on(world, at, night, dry, odds) {
                    self.lives.push((life, at));
                }
            }
        }
    }

    fn birds(
        &mut self,
        c: &mut Gd<CanvasItem>,
        art: &Art,
        world: &World,
        t: f64,
        (x0, y0, x1, y1): Bounds,
        night: bool,
    ) {
        if self.flight.as_ref().is_some_and(|f| t > f.until) {
            self.flight = None;
            self.next = t + 12.0 + 40.0 * self.roll() as f64;
        }
        if self.flight.is_none() && t >= self.next {
            self.send(world, t, (x0, y0, x1, y1), night);
        }
        let (Some(f), Some(sheet)) = (&self.flight, art.sheet("surface/birds")) else {
            return;
        };
        let gone = (t - f.start) as f32;
        let size = Vector2::splat(WINGS);
        for (n, beside) in f.flock.iter().enumerate() {
            // Wings beat for a while and are held for a while.
            let own = t as f32 * if f.kind == SMALL { 11.0 } else { 6.0 } + n as f32 * 1.7;
            let glides = f.kind != GOOSE && (own / 9.0).sin() > 0.1;
            let frame = if glides { 0 } else { own as u32 % 4 };
            let sway = Vector2::new(0.0, (own * 0.21).sin() * 7.0);
            let at = f.from + f.way * gone + *beside + sway - size / 2.0;
            let mut source = Rect2::new(Vector2::new(frame as f32, f.kind as f32) * WINGS, size);
            let mut place = Rect2::new((at / DOT).floor() * DOT, size);
            if f.way.x < 0.0 {
                // A negative width turns the picture round.
                source.size.x = -source.size.x;
            }
            let bird = place;
            place.position += SHADOW;
            c.draw_texture_rect_region_ex(&sheet, place, source)
                .modulate(Color::from_rgba(0.0, 0.0, 0.0, 0.22))
                .done();
            c.draw_texture_rect_region_ex(&sheet, bird, source).done();
        }
    }

    /// Somebody sets out across the view, by what the land is.
    fn send(&mut self, world: &World, t: f64, (x0, y0, x1, y1): Bounds, night: bool) {
        let land = world.land_sound(world.player().pos);
        let luck = self.roll();
        let kind = match land {
            _ if night => OWL,
            Some(LandSound::Heights) if luck < 0.6 => RAVEN,
            Some(LandSound::Heights) => KITE,
            Some(LandSound::Marsh | LandSound::Water) if luck < 0.4 => HERON,
            Some(LandSound::Marsh | LandSound::Water) => GOOSE,
            Some(LandSound::Wood) if luck < 0.75 => SMALL,
            Some(LandSound::Wood) => RAVEN,
            Some(LandSound::Farm) if luck < 0.6 => SMALL,
            _ if luck < 0.3 => KITE,
            _ if luck < 0.55 => RAVEN,
            _ if luck < 0.7 => GOOSE,
            _ => SMALL,
        };
        let count = match kind {
            GOOSE => 5 + (self.roll() * 5.0) as i32,
            SMALL => 6 + (self.roll() * 9.0) as i32,
            RAVEN => 1 + (self.roll() * 2.5) as i32,
            _ => 1,
        };
        let flock = (0..count)
            .map(|n| match kind {
                // Geese keep their wedge.
                GOOSE => {
                    let rank = ((n + 1) / 2) as f32;
                    let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                    Vector2::new(rank * 44.0, rank * 36.0 * side)
                }
                _ => {
                    let wide = if kind == SMALL { 150.0 } else { 90.0 };
                    Vector2::new(self.roll() * wide, (self.roll() - 0.5) * wide * 0.8)
                }
            })
            .collect::<Vec<_>>();
        let east = self.roll() < 0.5;
        let speed = match kind {
            HERON | KITE | OWL => 120.0,
            SMALL => 230.0,
            _ => 170.0,
        };
        let slant = (self.roll() - 0.5) * 0.35;
        let way = Vector2::new(if east { 1.0 } else { -1.0 }, slant) * speed;
        let (left, right) = (x0 as f32 * TILE - 80.0, x1 as f32 * TILE + 80.0);
        let y = (y0 as f32 + (y1 - y0) as f32 * (0.15 + 0.6 * self.roll())) * TILE;
        let from = Vector2::new(if east { left } else { right }, y);
        // The rest follow behind the first.
        let behind = if east { -1.0 } else { 1.0 };
        let flock = flock
            .into_iter()
            .map(|b| Vector2::new(b.x * behind, b.y))
            .collect();
        self.flight = Some(Flight {
            kind,
            from,
            way,
            start: t,
            until: t + ((right - left + 420.0) / speed) as f64,
            flock,
        });
    }
}

/// What lives on a tile, if anything does, by a number under a hundred.
fn lives_on(world: &World, at: GridPos, night: bool, dry: bool, odds: u32) -> Option<Life> {
    use dungeon_core::tile::Growth;
    let level = world.current_level();
    let tile = level.tile(at.x, at.y);
    let wet = |p: GridPos| {
        matches!(
            level.tile(p.x, p.y),
            dungeon_core::Tile::Water { .. } | dungeon_core::Tile::Bog { .. }
        )
    };
    let shore = wet(at)
        || Dir8::ALL
            .iter()
            .any(|d| wet(at.offset(d.delta().0, d.delta().1)));
    if let Some(growth) = tile.growth() {
        // Birches and oaks let go of a leaf now and then.
        let sheds = matches!(growth, Growth::Oak | Growth::Birch | Growth::Rowan);
        return (sheds && odds < 16).then_some(Life::Leaf);
    }
    if world.weather_here() == Some(Weather::Rain) {
        return match tile {
            dungeon_core::Tile::Water { .. } => Some(Life::Ripple),
            _ if odds < 12 => Some(Life::Splash),
            _ => None,
        };
    }
    world.land_sound(at)?;
    if !dry {
        return None;
    }
    let deep = matches!(tile, dungeon_core::Tile::Water { deep: true });
    if deep && odds > 27 {
        return Some(Life::Rise);
    }
    if night {
        let trees = world.land_sound(at) == Some(LandSound::Wood);
        if (trees || shore) && odds > 27 {
            return Some(Life::Bat);
        }
        return (odds < if trees { 5 } else { 0 } + if shore { 7 } else { 0 })
            .then_some(Life::Firefly);
    }
    if shore {
        return match odds {
            0..=2 => Some(Life::Dragonfly),
            3..=6 => Some(Life::Midges),
            7..=26 if matches!(tile, dungeon_core::Tile::Water { .. }) => Some(Life::Glint),
            _ => None,
        };
    }
    if tile.cover() == Some(dungeon_core::tile::Cover::Plough) {
        let scared = at.distance(world.player().pos) < 6;
        return (odds < 2 && !scared).then_some(Life::Crow);
    }
    let early = turn_of_day(world.turn()) < DAY_TURNS / 6;
    if early && odds < 14 && matches!(tile, dungeon_core::Tile::Grass { .. }) {
        return Some(Life::Dew);
    }
    let flowers = world
        .undergrowth(at)
        .is_some_and(|(u, _)| matches!(u, Under::Flowers | Under::Thistle | Under::Cotton));
    (flowers && odds < 24).then_some(Life::Butterfly)
}

/// Two points of light where an animal looks at the looter's own. A hunter's
/// are amber.
fn eyes(c: &mut Gd<CanvasItem>, at: GridPos, kind: ActorKind, t: f32) {
    let own = mix(at.x, at.y);
    // It blinks, and now and then looks elsewhere for a while.
    let (t, round) = (t + part(own, 1) * 20.0, 3.1 + part(own, 2) * 2.0);
    if t % round < 0.14 || (t * 0.21).sin() > 0.86 {
        return;
    }
    let (r, g, b) = match kind {
        ActorKind::Wolf | ActorKind::Fox | ActorKind::Bear => (1.0, 0.76, 0.30),
        _ => (0.72, 0.96, 0.74),
    };
    // How high it carries its head, and how far apart they are, in dots.
    let (high, wide) = match kind {
        ActorKind::Elk => (22.0, 4.0),
        ActorKind::Deer => (16.0, 3.0),
        ActorKind::Bear => (12.0, 4.0),
        ActorKind::Wolf | ActorKind::Boar => (9.0, 3.0),
        ActorKind::Sheep => (10.0, 3.0),
        _ => (4.0, 2.0),
    };
    let foot = Vector2::new(at.x as f32 + 0.5, at.y as f32 + 0.8) * TILE;
    for side in [-0.5, 0.5] {
        let eye = foot + Vector2::new(side * (wide + 1.0), -high) * DOT;
        c.draw_circle(eye, 3.5 * DOT, Color::from_rgba(r, g, b, 0.10));
        let corner = eye - Vector2::splat(DOT * 0.5);
        dot(c, corner, 1.0, 1.0, Color::from_rgba(r, g, b, 0.95));
    }
}

/// One of the small ones about its tile.
fn small(c: &mut Gd<CanvasItem>, life: Life, at: GridPos, t: f32, blown: f32) {
    let hash = mix(at.x, at.y);
    let own = |n: u32| part(hash, n);
    let middle = (Vector2::new(at.x as f32, at.y as f32) + Vector2::splat(0.5)) * TILE;
    let t = t + own(0) * 60.0;
    match life {
        Life::Butterfly => {
            let around = Vector2::new(
                (t * 0.7).sin() * 40.0 + (t * 1.9).sin() * 14.0,
                (t * 0.9 + 1.0).cos() * 26.0 + (t * 3.1).sin() * 7.0,
            );
            // Now and then it sits, and only opens and shuts.
            let sits = (t * 0.23).sin() > 0.55;
            let at = middle + if sits { Vector2::ZERO } else { around };
            let open = (t * if sits { 2.0 } else { 14.0 }).sin() > 0.0;
            let color = [
                Color::from_rgba(0.93, 0.90, 0.78, 1.0),
                Color::from_rgba(0.91, 0.66, 0.24, 1.0),
                Color::from_rgba(0.50, 0.62, 0.86, 1.0),
                Color::from_rgba(0.74, 0.34, 0.20, 1.0),
            ][(own(1) * 4.0) as usize % 4];
            if open {
                dot(c, at + Vector2::new(-2.0 * DOT, -DOT), 2.0, 2.0, color);
                dot(c, at + Vector2::new(DOT, -DOT), 2.0, 2.0, color);
            } else {
                dot(c, at + Vector2::new(-DOT, -2.0 * DOT), 1.0, 2.0, color);
                dot(c, at + Vector2::new(DOT, -2.0 * DOT), 1.0, 2.0, color);
            }
            dot(c, at, 1.0, 2.0, Color::from_rgba(0.13, 0.10, 0.09, 1.0));
        }
        Life::Midges => {
            let color = Color::from_rgba(0.10, 0.10, 0.09, 0.75);
            for n in 0..11 {
                let (a, b) = (own(10 + n), own(30 + n));
                let at = Vector2::new(
                    (t * (1.7 + a) + b * 40.0).sin() * (6.0 + 16.0 * b),
                    (t * (2.3 + b) + a * 40.0).cos() * (8.0 + 12.0 * a) - 22.0,
                );
                dot(c, middle + at, 1.0, 1.0, color);
            }
        }
        Life::Dragonfly => {
            // It stands in the air, and is somewhere else.
            let leg = (t * 0.55).floor();
            let spot = |k: f32| {
                let k = mix(hash as i32, k as i32);
                Vector2::new(part(k, 1) - 0.5, part(k, 2) - 0.5) * 2.4 * TILE
            };
            let along = ((t * 0.55 - leg) * 5.0).min(1.0);
            let (a, b) = (spot(leg), spot(leg + 1.0));
            let at = middle + a + (b - a) * along;
            let right = b.x > a.x;
            let body = Color::from_rgba(0.16, 0.47, 0.62, 1.0);
            dot(c, at + Vector2::new(-3.0 * DOT, 0.0), 6.0, 1.0, body);
            let head = if right { 3.0 } else { -4.0 };
            dot(
                c,
                at + Vector2::new(head * DOT, 0.0),
                1.0,
                1.0,
                Color::from_rgba(0.1, 0.2, 0.2, 1.0),
            );
            let wing = Color::from_rgba(0.86, 0.94, 0.94, 0.6);
            let up = if (t * 30.0).sin() > 0.0 { -3.0 } else { -2.0 };
            dot(c, at + Vector2::new(-DOT, up * DOT), 1.0, -up, wing);
            dot(c, at + Vector2::new(DOT, up * DOT), 1.0, -up, wing);
        }
        Life::Firefly => {
            let at = middle
                + Vector2::new(
                    (t * 0.31).sin() * 34.0 + (t * 0.83).sin() * 10.0,
                    (t * 0.27 + 2.0).cos() * 24.0,
                );
            let light = ((t * 1.1).sin() * 1.6 - 0.5).clamp(0.0, 1.0);
            if light > 0.0 {
                let glow = |a: f32| Color::from_rgba(0.80, 0.95, 0.42, a * light);
                c.draw_circle(at, 13.0, glow(0.10));
                c.draw_circle(at, 6.0, glow(0.22));
                dot(c, at - Vector2::splat(DOT * 0.5), 1.0, 1.0, glow(1.0));
            }
        }
        Life::Smoke => {
            // It climbs, thins out and leans the way the wind goes.
            for n in 0..PUFFS {
                let part = (t * 0.11 + n as f32 / PUFFS as f32).fract();
                let puff = mix(hash as i32 + n, (t * 0.11 + n as f32 / PUFFS as f32) as i32);
                let sway =
                    (t * 0.6 + part * 5.0).sin() * 9.0 * part + (self::part(puff, 1) - 0.5) * 12.0;
                let up = Vector2::new(sway + part * part * 70.0 * blown, -20.0 - part * 190.0);
                let thin = (part * 6.0).min(1.0) * (1.0 - part);
                let color = Color::from_rgba(0.72, 0.72, 0.72, 0.19 * thin);
                let wide = 5.0 + (part * 19.0).floor();
                for (short, tall) in [(0.0, 0.5), (2.0, 0.8), (4.0, 1.0)] {
                    let (w, h) = ((wide - short).max(1.0), (wide * tall).floor());
                    dot(c, middle + up - Vector2::new(w, h) * 0.5 * DOT, w, h, color);
                }
            }
            for n in 0..5 {
                let round = 1.6 + own(60 + n) * 1.8;
                let (turn, part) = ((t / round).floor(), (t % round) / round);
                let spark = mix(hash as i32 + 7 * n as i32, turn as i32);
                let lean = (self::part(spark, 1) - 0.5) * 34.0 + part * 14.0 * blown;
                let at = middle + Vector2::new(lean * part, -8.0 - part * 74.0);
                let hot = Color::from_rgba(1.0, 0.75 - part * 0.4, 0.25, 1.0 - part);
                dot(c, at, 1.0, 1.0, hot);
            }
        }
        Life::Dew => {
            for n in 0..5 {
                let at = middle + Vector2::new(own(20 + n) - 0.5, own(30 + n) - 0.5) * TILE * 0.9;
                // Each catches the sun for a moment as one looks along it.
                let light = ((t * 0.9 + own(40 + n) * 9.0).sin() * 3.0 - 1.9).clamp(0.12, 1.0);
                dot(
                    c,
                    at,
                    1.0,
                    1.0,
                    Color::from_rgba(0.88, 0.95, 0.97, 0.85 * light),
                );
                if light > 0.9 {
                    dot(
                        c,
                        at - Vector2::new(DOT, 0.0),
                        3.0,
                        1.0,
                        Color::from_rgba(0.9, 0.96, 1.0, 0.35),
                    );
                }
            }
        }
        Life::Ripple => {
            for n in 0..2 {
                let round = 1.3 + own(40 + n);
                let (turn, part) = ((t / round).floor(), (t % round) / 0.7);
                if part >= 1.0 {
                    continue;
                }
                let spot = mix(hash as i32 + n as i32, turn as i32);
                let at = middle + within(spot);
                let wide = 2.0 + (part * 6.0).floor() * 2.0;
                let color = Color::from_rgba(0.78, 0.87, 0.90, 0.55 * (1.0 - part));
                let tall = (wide * 0.25).floor().max(1.0);
                dot(
                    c,
                    at - Vector2::new(wide * 0.5, tall) * DOT,
                    wide,
                    1.0,
                    color,
                );
                dot(
                    c,
                    at + Vector2::new(-wide * 0.5, tall) * DOT,
                    wide,
                    1.0,
                    color,
                );
                dot(
                    c,
                    at - Vector2::new(wide * 0.5 + 1.0, 0.0) * DOT,
                    1.0,
                    1.0,
                    color,
                );
                dot(c, at + Vector2::new(wide * 0.5, 0.0) * DOT, 1.0, 1.0, color);
            }
        }
        Life::Splash => {
            let round = 0.9 + own(5);
            let (turn, part) = ((t / round).floor(), (t % round) / 0.28);
            if part < 1.0 {
                let spot = mix(hash as i32, turn as i32);
                let at = middle + within(spot);
                let color = Color::from_rgba(0.80, 0.88, 0.94, 0.6 * (1.0 - part));
                let out = 1.0 + (part * 3.0).floor();
                dot(c, at - Vector2::new(out, out) * DOT, 1.0, 1.0, color);
                dot(c, at + Vector2::new(out, -out) * DOT, 1.0, 1.0, color);
                dot(c, at, 1.0, 1.0, color);
            }
        }
        Life::Glint => {
            // A streak drifts with the stream, breaks in two and is gone.
            let round = 2.6 + 3.0 * own(2);
            let (turn, part) = ((t / round).floor(), (t % round) / 1.5);
            if part >= 1.0 {
                return;
            }
            let spot = mix(hash as i32, turn as i32);
            let at = middle + within(spot) + Vector2::new(part * 7.0, 0.0);
            let light = (part * std::f32::consts::PI).sin();
            let color = Color::from_rgba(0.74, 0.86, 0.88, 0.5 * light);
            let wide = 3.0 + (light * 5.0).floor();
            if part < 0.6 {
                dot(c, at, wide, 1.0, color);
            } else {
                dot(c, at, 2.0, 1.0, color);
                dot(c, at + Vector2::new(5.0 * DOT, 0.0), 3.0, 1.0, color);
            }
        }
        Life::Rise => {
            let round = 11.0 + 14.0 * own(2);
            let (turn, part) = ((t / round).floor(), (t % round) / 2.2);
            if part >= 1.0 {
                return;
            }
            let spot = mix(hash as i32, turn as i32);
            let at = middle + within(spot);
            if part < 0.08 {
                let fish = Color::from_rgba(0.62, 0.70, 0.70, 0.9);
                dot(c, at - Vector2::new(2.0, 2.0) * DOT, 4.0, 1.0, fish);
                dot(c, at - Vector2::new(1.0, 1.0) * DOT, 3.0, 1.0, fish);
            }
            // Two rings, one behind the other.
            for late in [0.0, 0.18] {
                let part = part - late;
                if part <= 0.0 {
                    continue;
                }
                let color = Color::from_rgba(0.76, 0.86, 0.88, 0.5 * (1.0 - part));
                let (wide, tall) = (3.0 + (part * 14.0).floor(), 1.0 + (part * 5.0).floor());
                for side in [-1.0, 1.0] {
                    let line = at + Vector2::new(-wide * 0.5, side * tall) * DOT;
                    dot(c, line, wide, 1.0, color);
                    let end = at + Vector2::new(side * (wide * 0.5 + 1.0), 0.0) * DOT;
                    dot(c, end, 1.0, tall.max(1.0), color);
                }
            }
        }
        Life::Crow => {
            // It stands, pecks, and hops on to the next clod.
            let leg = (t * 0.35).floor();
            let spot = |k: f32| within(mix(hash as i32, k as i32)) * 1.4;
            let part = t * 0.35 - leg;
            let along = ((part - 0.75) * 4.0).max(0.0);
            let (a, b) = (spot(leg), spot(leg + 1.0));
            let hop = (along * 9.4).sin().abs() * 3.0 * DOT;
            let at = middle + a + (b - a) * along - Vector2::new(0.0, hop);
            let side = if b.x > a.x { 1.0 } else { -1.0 };
            let pecks = along == 0.0 && (part * 26.0).sin() > 0.35;
            let ink = Color::from_rgba(0.07, 0.08, 0.11, 1.0);
            let sheen = Color::from_rgba(0.22, 0.26, 0.36, 1.0);
            let mut put = |x: f32, y: f32, wide: f32, tall: f32, color| {
                let left = if side > 0.0 { x } else { -x - wide };
                dot(c, at + Vector2::new(left, y) * DOT, wide, tall, color);
            };
            put(-3.0, 3.0, 6.0, 1.0, Color::from_rgba(0.0, 0.0, 0.0, 0.3));
            put(-5.0, 0.0, 2.0, 1.0, ink);
            put(-3.0, -2.0, 6.0, 4.0, ink);
            put(-2.0, -2.0, 4.0, 1.0, sheen);
            put(-1.0, 2.0, 1.0, 2.0, ink);
            put(1.0, 2.0, 1.0, 2.0, ink);
            let (x, y) = if pecks { (3.0, 1.0) } else { (2.0, -5.0) };
            put(x, y, 3.0, 3.0, ink);
            put(
                x + 3.0,
                y + 1.0,
                2.0,
                1.0,
                Color::from_rgba(0.34, 0.33, 0.32, 1.0),
            );
        }
        Life::Bat => {
            // Never the same way for as long as a breath.
            let around = Vector2::new(
                (t * 1.3).sin() * 96.0 + (t * 3.7).sin() * 30.0,
                (t * 1.7 + 1.0).cos() * 60.0 + (t * 4.9).sin() * 18.0 - 40.0,
            );
            let at = middle + around;
            let up = (t * 22.0).sin() > 0.0;
            let fur = Color::from_rgba(0.05, 0.05, 0.08, 0.95);
            let skin = Color::from_rgba(0.17, 0.15, 0.20, 0.95);
            dot(c, at + Vector2::new(-1.0, -1.0) * DOT, 2.0, 3.0, fur);
            for side in [-1.0, 1.0] {
                let left = |x: f32, wide: f32| if side > 0.0 { x } else { -x - wide };
                let (near, far) = if up { (-2.0, -4.0) } else { (-1.0, 1.0) };
                dot(
                    c,
                    at + Vector2::new(left(1.0, 2.0), near) * DOT,
                    2.0,
                    2.0,
                    skin,
                );
                dot(
                    c,
                    at + Vector2::new(left(3.0, 2.0), far) * DOT,
                    2.0,
                    2.0,
                    fur,
                );
            }
        }
        Life::Moths => {
            for n in 0..5 {
                let (a, b) = (own(50 + n), own(60 + n));
                let turn = t * (1.6 + 1.4 * a) * if n % 2 == 0 { 1.0 } else { -1.0 };
                let far = 26.0 + 30.0 * b + (t * 2.3 + a * 9.0).sin() * 12.0;
                let at = middle
                    + Vector2::new(turn.cos() * far, turn.sin() * far * 0.6 - 26.0)
                    + Vector2::new((t * 9.0 + b * 7.0).sin(), (t * 11.0).cos()) * 3.0;
                let open = (t * 26.0 + a * 6.0).sin() > 0.0;
                let color = Color::from_rgba(0.90, 0.82, 0.66, 0.9);
                dot(c, at, if open { 3.0 } else { 1.0 }, 1.0, color);
                dot(c, at + Vector2::new(DOT, DOT), 1.0, 1.0, color);
            }
        }
        Life::Leaf => {
            let round = 9.0 + 14.0 * own(2);
            let part = (t % round) / 4.5;
            if part >= 1.0 {
                return;
            }
            let swing = (part * 11.0 + own(3) * 6.0).sin();
            let at = middle
                + Vector2::new(
                    (own(4) - 0.5) * 40.0 + swing * 11.0 + part * 26.0 * blown,
                    -52.0 + part * 84.0,
                );
            let fade = (4.0 * (1.0 - part)).min(1.0);
            let color = [
                Color::from_rgba(0.80, 0.55, 0.18, fade),
                Color::from_rgba(0.66, 0.36, 0.14, fade),
                Color::from_rgba(0.55, 0.60, 0.24, fade),
            ][(own(1) * 3.0) as usize % 3];
            let flat = swing.abs() < 0.6;
            dot(
                c,
                at,
                if flat { 3.0 } else { 2.0 },
                if flat { 1.0 } else { 2.0 },
                color,
            );
        }
    }
}
