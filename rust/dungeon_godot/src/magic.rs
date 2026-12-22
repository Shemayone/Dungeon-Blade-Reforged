//! Short, interruptible rite playback in map pixels. No timers in the world.
use crate::art::{Art, Pose};
use crate::feedback::{center, label, stroke, Figure};
use crate::paint::TILE;
use dungeon_core::fight::Combatant;
use dungeon_core::liquids::Liquid;
use dungeon_core::rite::{Cast, CastOutcome as Outcome, Miscast, Price, RiteId as Rite};
use dungeon_core::spells::{School, Spell};
use dungeon_core::{ActorId, GridPos, World};
use godot::classes::{CanvasItem, Font};
use godot::prelude::*;
use std::f32::consts::PI;

const RELEASE: f32 = 0.21;
const CONTACT: f32 = 0.46;
const END: f32 = 0.98;
const GOLD: Color = Color::from_rgba8(229, 194, 128, 255);
const SCARLET: Color = Color::from_rgba8(229, 133, 111, 255);
const JADE: Color = Color::from_rgba8(182, 203, 163, 255);
const ICE: Color = Color::from_rgba8(154, 226, 249, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Gravefire,
    BlackSun,
    Bloodthorn,
}

impl Family {
    fn for_cast(cast: &Cast) -> Self {
        match cast
            .spell
            .map(|s| s.def().school)
            .or_else(|| cast.ritual.map(|r| r.school()))
        {
            Some(School::Arcane) => Self::BlackSun,
            Some(School::Blood) => Self::Bloodthorn,
            Some(School::Necromancy) => Self::Gravefire,
            None => Self::of(cast.rite),
        }
    }

    // This is a choice of pictures only. The rite and its outcome come from the event.
    fn of(rite: Rite) -> Self {
        match rite {
            Rite::CorpseLight
            | Rite::SpeakWithTheDead
            | Rite::StillTheRestless
            | Rite::BindAWhisperer
            | Rite::BindTheRisen
            | Rite::CallTheBones
            | Rite::TheLongSleep => Self::Gravefire,
            Rite::BlackFire
            | Rite::Shroud
            | Rite::GraveSight
            | Rite::Unseal
            | Rite::WardTheThreshold
            | Rite::NameTheDead => Self::BlackSun,
            Rite::BloodMend
            | Rite::RedSight
            | Rite::BloodRite
            | Rite::SeverTheThread
            | Rite::BorrowedStrength => Self::Bloodthorn,
        }
    }

    fn sheet(self) -> &'static str {
        match self {
            Self::Gravefire => "magic/gravefire",
            Self::BlackSun => "magic/black_sun",
            Self::Bloodthorn => "magic/bloodthorn",
        }
    }

    fn ink(self) -> Color {
        match self {
            Self::Gravefire => JADE,
            Self::BlackSun => Color::from_rgba8(206, 182, 211, 255),
            Self::Bloodthorn => Color::from_rgba8(229, 171, 130, 255),
        }
    }
}

// One source pixel is half a map pixel, just like the actor underneath it.
struct Sprite {
    frame: u32,
    at: Vector2,
    left: bool,
    angle: f32,
    trim: f32,
}

impl Sprite {
    fn new(frame: u32, at: Vector2, left: bool) -> Self {
        Self {
            frame,
            at,
            left,
            angle: 0.,
            trim: 0.,
        }
    }

    fn draw(&self, c: &mut Gd<CanvasItem>, art: &Art, family: Family) {
        let Some(sheet) = art.sheet(family.sheet()) else {
            return;
        };
        // Only the travelling frames have an off-centre pivot to accommodate the tail.
        let pivot = if (8..20).contains(&self.frame) {
            40.
        } else {
            32.
        };
        let size = Vector2::new(64. - self.trim, 64.);
        let src = Rect2::new(Vector2::new(self.frame as f32 * 64. + self.trim, 0.), size);
        let dest = Rect2::new(Vector2::new(self.trim - pivot, -32.) * 0.5, size * 0.5);
        let scale = Vector2::new(if self.left { -1. } else { 1. }, 1.);
        c.draw_set_transform_ex((self.at * 2.).round() * 0.5)
            .rotation(self.angle)
            .scale(scale)
            .done();
        c.draw_texture_rect_region(&sheet, dest, src);
        c.draw_set_transform(Vector2::ZERO);
    }
}

pub struct Magic {
    cast: Cast,
    time: f32,
    right: bool,
    payment: String,
    caption: String,
}

impl Magic {
    pub fn start(world: &World, cast: &Cast) -> Option<Self> {
        if cast.from.level != world.player().pos.level || !world.is_visible(cast.from) {
            return None;
        }
        let mut cast = cast.clone();
        cast.area.retain(|p| world.is_visible(*p));
        if !world.is_visible(cast.to) {
            cast.to = cast.from;
            cast.subject = None;
        }
        let right = if cast.to.x == cast.from.x {
            world.player().facing_right
        } else {
            cast.to.x > cast.from.x
        };
        let payment = cast
            .prices
            .iter()
            .map(price)
            .collect::<Vec<_>>()
            .join(" · ");
        let caption = result(&cast);
        Some(Self {
            cast,
            time: 0.,
            right,
            payment,
            caption,
        })
    }

    pub fn finished(&mut self, delta: f32) -> bool {
        self.time += delta.min(0.05);
        self.time >= END
    }

    pub fn stage(&self) -> &'static str {
        if self.time < RELEASE {
            "gather"
        } else if self.time < (RELEASE + CONTACT) * 0.5 {
            "release"
        } else if self.time < CONTACT {
            "flight"
        } else if self.time < CONTACT + 0.11 {
            "impact"
        } else if self.time < 0.70 {
            "beat"
        } else {
            "settle"
        }
    }

    fn progress(&self) -> f32 {
        ((self.time - CONTACT) / (END - CONTACT)).clamp(0., 1.)
    }

    fn works(&self) -> bool {
        matches!(
            self.cast.outcome,
            Outcome::Success | Outcome::Critical | Outcome::Miscast(Miscast::DoubleAndAged)
        )
    }

    fn study(&self) -> bool {
        matches!(
            self.cast.outcome,
            Outcome::Learned | Outcome::KeptScroll | Outcome::LostScroll
        )
    }

    pub fn affects(&self, id: ActorId) -> bool {
        id == ActorId::PLAYER
            || self.cast.subject.is_some_and(|s| s.id == id)
            || self.cast.raised == Some(id)
    }

    pub fn falling_at(&self, tile: GridPos) -> bool {
        self.cast.fell && self.cast.subject.is_some_and(|s| s.at == tile)
    }

    pub fn figure(
        &self,
        id: ActorId,
        world: &World,
        rest: Pose,
        next: Option<Combatant>,
    ) -> Option<Figure> {
        let c = &self.cast;
        let t = self.progress();
        if id == ActorId::PLAYER {
            return Some(Figure {
                tile: c.from,
                right: self.right,
                hits: 0,
                pose: if t < 0.48 { Pose::Strike } else { rest },
                offset: Vector2::ZERO,
            });
        }
        let actor = world.actor(id);
        if c.raised == Some(id) {
            if self.time < CONTACT || (!actor.alive && next.is_none()) {
                return None;
            }
            return Some(Figure {
                tile: next.map_or(actor.pos, |s| s.at),
                right: actor.facing_right,
                hits: next.map_or(actor.hits_taken, |s| s.hits_taken),
                pose: if t < 0.22 { Pose::Fallen } else { Pose::Idle },
                offset: Vector2::DOWN * (5. - t * 13.).max(0.).round(),
            });
        }
        let who = c.subject?;
        let hit = c.hits_after > who.hits_taken || c.fell;
        let mut f = Figure {
            tile: who.at,
            right: actor.facing_right,
            hits: who.hits_taken,
            pose: rest,
            offset: Vector2::ZERO,
        };
        if c.rite == Rite::StillTheRestless && t < 0.18 {
            f.pose = Pose::Idle;
        }
        if self.time >= CONTACT && hit {
            f.hits = if c.fell { 0 } else { c.hits_after };
            if c.fell && t > 0.30 {
                f.pose = Pose::Fallen;
            }
            f.offset = self.recoil();
        }
        let dest = next.map_or(actor.pos, |s| s.at);
        if !c.fell && t > 0.63 && who.at.is_adjacent(dest) && world.is_visible(dest) {
            f.offset += ((center(dest) - center(who.at)) * ((t - 0.63) / 0.37)).round();
        }
        Some(f)
    }

    fn recoil(&self) -> Vector2 {
        let Some(who) = self.cast.subject else {
            return Vector2::ZERO;
        };
        if !self.cast.fell && self.cast.hits_after <= who.hits_taken {
            return Vector2::ZERO;
        }
        let d = center(who.at) - center(self.cast.from);
        (d / d.length().max(1.) * (6. - 19. * self.progress()).max(0.)).round()
    }

    fn sprite(&self, hand: Vector2) -> Option<Sprite> {
        if self.study() {
            return None;
        }
        let left = !self.right;
        if self.time < RELEASE {
            let frame = (8. * self.time / RELEASE) as u32;
            return Some(Sprite::new(frame.min(7), hand, left));
        }
        let phase = ((self.time - RELEASE) / (CONTACT - RELEASE)).min(1.);
        if !self.works() {
            // The same small shape unwinds in the fingers. Nothing leaves the caster.
            return (self.time < CONTACT).then(|| {
                Sprite::new(
                    7 - (phase * 7.) as u32,
                    hand + Vector2::DOWN * (phase * 3.),
                    left,
                )
            });
        }
        let from = center(self.cast.from);
        let mut to = center(self.cast.to);
        let here = self.cast.from == self.cast.to;
        if here && self.cast.rite == Rite::CorpseLight {
            to += Vector2::new(if left { -8. } else { 8. }, -8.);
        }
        if self.time >= CONTACT {
            let frame = 20 + (self.progress() * 12.) as u32;
            return (frame < 31).then(|| Sprite::new(frame, to + self.recoil(), left));
        }
        let travel = phase * (0.68 + 0.32 * phase);
        let lift = if here {
            4.
        } else if Family::for_cast(&self.cast) == Family::Gravefire {
            2.
        } else {
            0.5
        };
        let at = hand + (to - hand) * travel + Vector2::UP * (PI * travel).sin() * lift;
        if here {
            // Carry the ember back to the body without a horizontal tail across the face.
            return Some(Sprite::new(4 + (phase * 4.) as u32, at, left));
        }
        let mut sprite = Sprite::new(8 + (phase * 12.) as u32, at, left);
        let d = to - from;
        sprite.angle = (if left { -d.y } else { d.y }).atan2(d.x.abs());
        // Uncover the trail as the head moves. Keep the leading shape intact at release.
        sprite.trim = (40. - 2. * (at - hand).length()).round().clamp(0., 23.);
        Some(sprite)
    }

    pub fn draw(&self, c: &mut Gd<CanvasItem>, font: &Gd<Font>, art: &Art) {
        let cast = &self.cast;
        let from = center(cast.from);
        let hand = from + Vector2::new(if self.right { 12. } else { -12. }, -4.);
        let to = center(cast.to);
        let family = Family::for_cast(cast);
        let t = self.progress();
        let bad = matches!(cast.outcome, Outcome::Miscast(_) | Outcome::LostScroll);
        if let Some(sprite) = self.sprite(hand) {
            sprite.draw(c, art, family);
        }
        if self.works() && self.time >= RELEASE {
            if let Some(s) = cast.spell {
                self.spell_effect(c, s, family.ink());
            }
        }
        if self.study() && self.time < CONTACT {
            scroll(c, hand, self.time / CONTACT);
        }
        if self.time >= CONTACT {
            let at = if self.works() { to } else { from };
            let ink = if bad || (!self.works() && !self.study()) {
                SCARLET
            } else if self.study() || cast.outcome == Outcome::Critical {
                GOLD
            } else {
                family.ink()
            };
            if bad && !self.works() && t < 0.6 {
                for n in -5..=5 {
                    if n != 2 {
                        for sign in [-1, 1] {
                            pixel(c, hand, sign * n, n, SCARLET);
                        }
                    }
                }
            } else if cast.outcome == Outcome::Critical && t < 0.5 {
                let p = at + Vector2::new(-8., -6. - (t * 6.).round());
                for n in -3..=3 {
                    pixel(c, p, 0, n, GOLD);
                    if t < 0.3 {
                        pixel(c, p, n, 0, GOLD);
                    }
                }
            }
            // Keep the outcome away from the caster and its cost caption.
            let y = if at.y > from.y { 28. } else { -21. };
            label(
                c,
                font,
                at + Vector2::DOWN * (y - (2. * t).round()),
                &self.caption,
                ink,
                19,
            );
        }
        if !self.payment.is_empty() && self.time >= RELEASE {
            let below_target = self.works() && to.y > from.y;
            let y = if below_target { -21. } else { 28. };
            label(
                c,
                font,
                from + Vector2::DOWN * y,
                &self.payment,
                SCARLET,
                19,
            );
        }
    }
}

impl Magic {
    // All positions come from the resolved event. Playback never retargets a
    // spell after creatures have moved or a body has been removed.
    fn spell_effect(&self, c: &mut Gd<CanvasItem>, s: Spell, ink: Color) {
        let flight = ((self.time - RELEASE) / (CONTACT - RELEASE)).clamp(0., 1.);
        let fade = 1. - self.progress();
        if fade <= 0.2 {
            return;
        }
        let from = center(self.cast.from);
        let mut previous = from;
        for (i, &p) in self.cast.area.iter().enumerate() {
            let at = center(p);
            let d = at - from;
            let unit = d / d.length().max(1.);
            let side = Vector2::new(-unit.y, unit.x);
            let seed = p.x * 23 + p.y * 7 + (self.time * 22.) as i32;
            match s {
                Spell::ChainLightning => {
                    if (i as f32) > flight * self.cast.area.len() as f32 {
                        continue;
                    }
                    // Vary the kinks, but keep both ends on the same bodies.
                    let arc = at - previous;
                    let perp = Vector2::new(-arc.y, arc.x) / arc.length().max(1.);
                    let mut a = previous;
                    for k in 1..=7 {
                        let shift = if k == 7 {
                            0
                        } else {
                            (seed * 13 + k * 37).rem_euclid(11) - 5
                        };
                        let b = (previous + arc * (k as f32 / 7.) + perp * shift as f32).round();
                        c.draw_line_ex(a, b, Color::from_rgba(0.27, 0.61, 1., fade * 0.52))
                            .width(4.)
                            .done();
                        c.draw_line(a, b, Color::from_rgba(0.93, 0.98, 1., fade));
                        a = b;
                    }
                    previous = at;
                }
                Spell::WindBlow => {
                    let head = from + d * flight + unit * (12. * (1. - fade));
                    for n in -1..=1 {
                        let tip = head + side * (n as f32 * 6.);
                        let tail = tip - unit * (5. + fade * 6.);
                        let fleck = Color::from_rgba(0.77, 0.93, 0.98, 0.82 * fade);
                        c.draw_line(tail.round(), tip.round(), fleck);
                        c.draw_line(tip.round(), (tip + side * 2. - unit * 2.).round(), fleck);
                    }
                }
                Spell::FireHands => {
                    if i as f32 <= flight * self.cast.area.len() as f32 {
                        flame(c, at + Vector2::DOWN * 6., seed, fade);
                    }
                }
                Spell::BlackFire => {
                    if i as f32 <= flight * self.cast.area.len() as f32 {
                        let radius = fade * 5.;
                        c.draw_circle(at, radius + 1., Color::from_rgba(0.54, 0.41, 0.75, fade));
                        c.draw_circle(at, radius, Color::from_rgba(0.04, 0.03, 0.09, fade));
                    }
                }
                _ if self.time >= CONTACT => {
                    // A broken circle leaves the figure and floor legible.
                    let r = 5. + 8. * (1. - fade);
                    for n in 0..8 {
                        let a = n as f32 * PI * 0.25 + self.time * 2.;
                        let pt = at + Vector2::new(a.sin(), a.cos()) * r;
                        block(c, pt, 2., 1., Color::from_rgba(ink.r, ink.g, ink.b, fade));
                    }
                }
                _ => {}
            }
        }
    }
}

fn block(c: &mut Gd<CanvasItem>, p: Vector2, w: f32, h: f32, color: Color) {
    c.draw_rect(Rect2::new(p.round(), Vector2::new(w, h)), color);
}

fn flame(c: &mut Gd<CanvasItem>, base: Vector2, seed: i32, alpha: f32) {
    let outer = Color::from_rgba(0.97, 0.29, 0.07, 0.85 * alpha);
    let mid = Color::from_rgba(1., 0.62, 0.12, 0.95 * alpha);
    let core = Color::from_rgba(1., 0.91, 0.52, alpha);
    c.draw_circle(
        base + Vector2::UP * 5.,
        12.,
        Color::from_rgba(1., 0.38, 0.07, 0.16 * alpha),
    );
    for n in -2i32..=2 {
        let h = (13 - 3 * n.abs() + (seed * 13 + n * 7).rem_euclid(7)) as f32;
        let foot = base + Vector2::RIGHT * (n as f32 * 4.);
        block(c, foot - Vector2::new(2., h * 0.72), 5., h * 0.72, outer);
        block(c, foot - Vector2::new(1., h), 2., h * 0.65, mid);
        block(c, foot - Vector2::new(1., h * 0.42), 3., h * 0.42, core);
        if (seed + n) % 3 == 0 {
            block(c, foot - Vector2::new(1., h + 4.), 1., 2., mid);
        }
    }
}

fn stain(c: &mut Gd<CanvasItem>, at: Vector2, kind: Liquid, seed: i32, large: bool, dry: bool) {
    let (dark, body, glint) = match kind {
        Liquid::Oil => (
            Color::from_rgba8(16, 12, 25, 206),
            Color::from_rgba8(51, 41, 57, 232),
            Color::from_rgba8(195, 160, 91, 225),
        ),
        Liquid::Water => (
            Color::from_rgba8(11, 35, 53, 156),
            Color::from_rgba8(36, 100, 132, 165),
            Color::from_rgba8(160, 218, 232, 218),
        ),
        Liquid::Blood if dry => (
            Color::from_rgba8(40, 13, 13, 186),
            Color::from_rgba8(83, 29, 25, 215),
            Color::from_rgba8(118, 50, 37, 187),
        ),
        Liquid::Blood => (
            Color::from_rgba8(49, 4, 8, 214),
            Color::from_rgba8(140, 24, 31, 238),
            Color::from_rgba8(234, 84, 66, 235),
        ),
    };
    let p = at + Vector2::new((seed % 5 - 2) as f32, (seed % 3 - 1) as f32);
    let size = if large { 1. } else { 0.65 };
    // Offset lobes and a few small satellite drops give adjacent pools
    // separate silhouettes even in a dark corridor.
    for (dx, dy, w, h) in [
        (-10., -3., 21., 7.),
        (-7., -6., 12., 10.),
        (-4., 2., 11., 4.),
        (5., -4., 7., 6.),
    ] {
        let at = p + Vector2::new(dx, dy) * size;
        block(c, at - Vector2::ONE, w * size + 2., h * size + 2., dark);
        block(c, at, w * size, h * size, body);
    }
    block(c, p - Vector2::new(6., 3.) * size, 4., 1., glint);
    block(c, p + Vector2::new(4., 2.) * size, 2., 1., glint);
    for n in 0..4 {
        let x = (seed + n * 13).rem_euclid(27) - 13;
        let y = (seed * 3 + n * 5).rem_euclid(15) - 7;
        block(c, p + Vector2::new(x as f32, y as f32), 2., 2., body);
    }
}

/// Visible cells only. These marks change between turns, independently of
/// ground chunks, and sit beneath the things lying on the cell.
pub fn spell_tile(c: &mut Gd<CanvasItem>, w: &World, p: GridPos, at: Vector2, time: f32) {
    let middle = at + Vector2::splat(TILE * 0.5);
    let seed = p.x * 23 + p.y * 17;
    if let Some(spill) = w.spills().iter().find(|spill| spill.at == p) {
        let dry = spill.liquid == Liquid::Blood && !w.blood_bonus(p).is_some_and(|x| x >= 0);
        stain(c, middle, spill.liquid, seed, spill.large, dry);
    }
    if w.small_fires().iter().any(|f| f.pos == p) {
        flame(
            c,
            middle + Vector2::DOWN * 8.,
            seed + (time * 11.) as i32,
            1.,
        );
    }
    if w.force_wall(p) {
        let vertical = w.force_wall(p.offset(0, 1)) || w.force_wall(p.offset(0, -1));
        let axis = if vertical {
            Vector2::DOWN
        } else {
            Vector2::RIGHT
        };
        let side = if vertical {
            Vector2::RIGHT
        } else {
            Vector2::DOWN
        };
        let a = middle - axis * (TILE * 0.5);
        let b = a + axis * TILE;
        c.draw_line_ex(a, b, Color::from_rgba8(69, 92, 178, 134))
            .width(12.)
            .done();
        for sign in [-1., 1.] {
            let d = side * (sign * 4.);
            c.draw_line(a + d, b + d, Color::from_rgba8(141, 205, 252, 205));
        }
        let step = (time * 12.) as i32;
        for n in 0..4 {
            let t = (step + seed + n * 8).rem_euclid(32) as f32;
            let d = side * ((step / 4 + n * 5).rem_euclid(7) - 3) as f32;
            block(c, a + d + axis * t, 2., 2., ICE);
        }
    }
    if w.necro_skull(p) {
        let bone = Color::from_rgba8(221, 208, 171, 255);
        let shade = Color::from_rgba8(52, 37, 47, 255);
        let base = middle + Vector2::new(4., 6.);
        block(c, base - Vector2::ONE, 11., 8., shade);
        block(c, base, 9., 6., bone);
        block(c, base + Vector2::new(2., 5.), 5., 3., bone);
        for x in [1., 6.] {
            block(c, base + Vector2::new(x, 2.), 2., 2., shade);
        }
        block(c, base + Vector2::new(4., 4.), 1., 2., shade);
    }
    if w.necro_bier() == Some(p) {
        let lift = (time * 2.).sin().round();
        let base = middle + Vector2::DOWN * lift;
        let wood = Color::from_rgba8(97, 63, 41, 255);
        for x in [-9., 9.] {
            let p = base + Vector2::RIGHT * x;
            stroke(c, p + Vector2::UP * 12., p + Vector2::DOWN * 12., GOLD, 2.);
        }
        for y in [-7., -2., 3.] {
            block(c, base + Vector2::new(-8., y), 17., 4., wood);
        }
        for y in [-5., 4.] {
            stroke(
                c,
                base + Vector2::new(-8., y),
                base + Vector2::new(8., y),
                JADE,
                1.,
            );
        }
    }
    if w.arcane().footsteps.as_ref().is_some_and(|f| f.at == p) {
        let phase = (time * 2.) as i32;
        for n in 0..2 {
            let x = if (phase + n) % 2 == 0 { -4. } else { 4. };
            let foot = middle + Vector2::new(x, n as f32 * 8. - 6.);
            block(c, foot, 3., 4., ICE);
            block(c, foot + Vector2::DOWN * 5., 3., 2., ICE);
        }
    }
}

/// The two waiting circles persist on the map. A line of light traces
/// the circle being drawn, in step with the remaining preparation.
pub fn circles(c: &mut Gd<CanvasItem>, w: &World, time: f32) {
    let here = w.player().pos;
    for (p, ink) in w
        .severing_circles()
        .map(|pos| (pos, ICE))
        .chain(w.binding_circle().map(|pos| (pos, JADE)))
    {
        if p.level == here.level && w.is_remembered(p) {
            seal(c, center(p), TILE * 1.36, ink, 1., time);
        }
    }
    if let Some(dungeon_core::Job::Ritual { rite, done, .. }) = w.task().map(|t| t.job) {
        let ink = match rite.school() {
            School::Arcane => ICE,
            School::Blood => SCARLET,
            School::Necromancy => JADE,
        };
        let progress = done as f32 / rite.turns().max(1) as f32;
        let radius = TILE * (rite.radius() as f32 + 0.36).max(0.65);
        seal(c, center(here), radius, ink, progress, time);
    }
}

fn seal(c: &mut Gd<CanvasItem>, at: Vector2, radius: f32, ink: Color, progress: f32, time: f32) {
    let mut faded = ink;
    faded.a = 0.45;
    let mut glow = ink;
    glow.a = 0.11;
    let start = -PI * 0.5;
    let end = start + PI * 2. * progress;
    c.draw_arc(at, radius, start, start + PI * 2., 64, faded);
    c.draw_arc_ex(at, radius - 3., start, end, 64, glow)
        .width(6.)
        .done();
    c.draw_arc(at, radius - 3., start, end, 64, ink);
    for n in 0..8 {
        let t = PI * n as f32 / 4. + start;
        let ray = Vector2::new(t.cos(), t.sin());
        let mid = at + ray * radius;
        let side = ray.orthogonal() * 3.;
        let a = mid + ray * 4.;
        let b = mid - ray * 6.;
        if t < end {
            c.draw_circle(mid, 5. + (t + time * 3.).sin(), glow);
            stroke(c, a, mid + side, ink, 1.);
            stroke(c, a, mid - side, ink, 1.);
            stroke(c, b, mid + side, ink, 1.);
            stroke(c, b, mid - side, ink, 1.);
        } else {
            stroke(c, mid, b, faded, 1.);
        }
    }
}

pub fn spell_caster(c: &mut Gd<CanvasItem>, w: &World, at: Vector2, time: f32) {
    let mid = at + Vector2::splat(TILE * 0.5);
    if w.mistform() {
        for n in 0..11 {
            let phase = (n as f32 * 0.47 + time * 0.48).fract();
            let x = (phase * 5. + n as f32).sin() * 7.;
            let center = mid + Vector2::new(x, 11. - phase * 20.);
            let opacity = 0.46 * (PI * phase).sin();
            c.draw_circle(
                center.round(),
                5.,
                Color::from_rgba(0.68, 0.85, 0.91, opacity),
            );
            block(
                c,
                center - Vector2::new(6., 2.),
                13.,
                1.,
                Color::from_rgba(0.83, 0.94, 1., opacity),
            );
        }
    }
    if w.orb_radius().is_some() {
        let orb = mid + Vector2::new(10., -13. + (time * 2.7).sin().round() * 2.);
        c.draw_circle(orb, 8., Color::from_rgba8(108, 192, 244, 34));
        c.draw_circle(orb, 5., Color::from_rgba8(121, 208, 255, 86));
        c.draw_circle(orb, 3., ICE);
        block(c, orb - Vector2::new(2., 2.), 3., 3., Color::WHITE);
    }
    let count = i32::from(w.arcane().shield);
    for i in 0..count {
        let p = mid + Vector2::new((i as f32 - (count - 1) as f32 * 0.5) * 5., 14.);
        block(
            c,
            p - Vector2::splat(1.),
            3.,
            3.,
            Color::from_rgba8(40, 45, 95, 255),
        );
        block(c, p, 2., 2., ICE);
    }
}

fn price(p: &Price) -> String {
    let w = &dungeon_core::hints::words().magic;
    match p {
        Price::Blood => w.blood.clone(),
        Price::Nerve(n) => w.dread.replace("{n}", &n.to_string()),
        Price::Mark(n) => w.marks.replace("{n}", &n.to_string()),
        Price::Attention(n) => w.attention.replace("{n}", &n.to_string()),
        Price::Offering(n) => w.offering.replace("{n}", &n.to_string()),
        Price::Years => w.years.clone(),
        Price::Weakness => w.weakness.clone(),
    }
}

fn result(c: &Cast) -> String {
    let text = dungeon_core::hints::words();
    let w = &text.magic;
    let combat = &text.combat;
    match c.outcome {
        Outcome::Failed | Outcome::Interrupted => w.failed.clone(),
        Outcome::Miscast(Miscast::Reversed) => w.reversed.clone(),
        Outcome::Miscast(_) => w.miscast.clone(),
        Outcome::Learned => format!(
            "{} · {}",
            w.learned,
            c.spell.map_or_else(
                || c.ritual.map_or_else(|| c.rite.name(), |r| r.name()),
                Spell::name
            )
        ),
        Outcome::KeptScroll => w.kept.clone(),
        Outcome::LostScroll => w.lost.clone(),
        Outcome::Success | Outcome::Critical => {
            let what = if let Some(spell) = c.spell {
                spell.name()
            } else if let Some(ritual) = c.ritual {
                ritual.name()
            } else {
                match c.rite {
                    Rite::BlackFire if c.fell => &combat.fell,
                    Rite::BlackFire => {
                        match c.subject.map(|s| c.hits_after.saturating_sub(s.hits_taken)) {
                            Some(0) => &w.resisted,
                            Some(1) => &combat.hit,
                            Some(_) => &combat.hard,
                            None => c.rite.name(),
                        }
                    }
                    Rite::BloodMend => &w.mended,
                    Rite::StillTheRestless => &w.asleep,
                    Rite::BindTheRisen => &w.ally,
                    Rite::CallTheBones if c.raised.is_some() => &w.ally,
                    Rite::SeverTheThread => &combat.freed,
                    _ => c.rite.name(),
                }
            };
            if c.outcome == Outcome::Critical {
                format!("{} · {what}", combat.critical)
            } else {
                what.to_string()
            }
        }
    }
}

fn pixel(c: &mut Gd<CanvasItem>, at: Vector2, x: i32, y: i32, color: Color) {
    let pos = at + Vector2::new(x as f32, y as f32) * 0.5;
    c.draw_rect(Rect2::new(pos, Vector2::splat(0.5)), color);
}

fn scroll(c: &mut Gd<CanvasItem>, at: Vector2, phase: f32) {
    let w = 2 + (phase * 4.).round() as i32;
    for y in -6i32..=6 {
        let roll = y == -6 || y == 6;
        let edge = w + i32::from(roll);
        for x in -edge..=edge {
            let ink = if roll || x.abs() == w {
                Color::from_rgba8(160, 114, 68, 255)
            } else if y % 3 == 0 && x.abs() < w - 1 {
                Color::from_rgba8(52, 33, 25, 255)
            } else {
                GOLD
            };
            pixel(c, at, x, y, ink);
        }
    }
}

// These marks follow the active effects. Loading, expiry and crossing a
// level need no special handling and no animation state survives a save.
pub fn durations(w: &World) -> impl Iterator<Item = (&'static str, u64)> {
    let s = w.sorcery();
    let l = w.later();
    let now = w.turn();
    let a = w.arcane();
    let expiry = |pair: Option<(ActorId, u64)>| {
        pair.filter(|(id, _)| w.actor(*id).alive)
            .map_or(0, |(_, until)| until)
    };
    [
        (Rite::Shroud.name(), l.shroud_until),
        (Rite::CallTheBones.name(), expiry(l.called)),
        (Rite::BindTheRisen.name(), expiry(s.bound_dead)),
        (Rite::GraveSight.name(), l.grave_until),
        (Rite::RedSight.name(), s.red_until),
        (
            dungeon_core::ritual::Ritual::BloodScrying.name(),
            w.scry_until(),
        ),
        (Rite::BorrowedStrength.name(), l.strong_until),
        (Spell::Mistform.name(), a.mist_until),
        (Spell::WizardLightOrb.name(), a.orb_until),
        (Spell::WallOfForce.name(), a.wall_until),
        (
            Spell::PhantomFootsteps.name(),
            a.footsteps.as_ref().map_or(0, |f| f.until),
        ),
        (Spell::Ironblood.name(), w.blood().iron_until),
        (Spell::BloodMirror.name(), expiry(w.blood().mirror)),
        (
            dungeon_core::hints::words().magic.darkness.as_str(),
            s.dark_until,
        ),
    ]
    .into_iter()
    .chain(
        w.necro_timers()
            .into_iter()
            .map(|(s, until)| (s.name(), until)),
    )
    .filter(move |(_, until)| *until > now)
    .map(move |(name, until)| (name, until - now))
    .chain((a.shield > 0).then_some((Spell::SpellShield.name(), u64::from(a.shield))))
}

pub fn veil(c: &mut Gd<CanvasItem>, at: Vector2, time: f32) {
    for n in 0..6 {
        let step = (time * 9.) as i32 + n * 5;
        let side = if n % 2 == 0 { -1 } else { 1 };
        let x = side * (19 + step / 4 % 6);
        let y = 16 - step % 32;
        pixel(c, at, x, y, Color::from_rgba8(136, 105, 150, 255));
        pixel(c, at, x, y + 1, Color::from_rgba8(71, 52, 87, 255));
    }
}

pub fn ally_mark(c: &mut Gd<CanvasItem>, w: &World, id: ActorId, at: Vector2) {
    if w.necro_servant(id)
        || [w.later().called, w.sorcery().bound_dead]
            .into_iter()
            .flatten()
            .any(|(who, until)| id == who && until > w.turn())
    {
        let p = at + Vector2::new(TILE / 2., TILE - 1.);
        for x in [-5., 5.] {
            stroke(c, p + Vector2::RIGHT * x, p + Vector2::DOWN * 3., JADE, 1.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{feedback::Feedback, qa::magic_arena};
    use dungeon_core::{Action, Event};

    fn play(case: &str, seed: u64) -> (World, Feedback) {
        let mut world = magic_arena(case, seed).unwrap();
        let events = world.perform(world.rite_rows()[0].act);
        let mut playback = Feedback::default();
        playback.start(&world, &events);
        (world, playback)
    }

    #[test]
    fn ranged_sprites_face_the_mark_and_recoil_with_it() {
        let (w, f) = play("fire", 7);
        let mut m = f.magic.unwrap();
        assert_eq!(Family::of(m.cast.rite), Family::BlackSun);
        let target = m.cast.subject.unwrap().id;
        m.time = CONTACT;
        let contact = m.sprite(Vector2::ZERO).unwrap();
        let figure = m.figure(target, &w, Pose::Idle, None).unwrap();
        assert_eq!(contact.frame, 20);
        assert_eq!(contact.at, center(figure.tile) + figure.offset);
        assert_ne!(figure.offset, Vector2::ZERO);

        for (x, y) in [(4, 0), (-4, 0), (0, 3), (0, -3), (-2, -2), (1, 0)] {
            m.cast.to = m.cast.from.offset(x, y);
            m.right = x > 0;
            let from = center(m.cast.from);
            let hand = from + Vector2::new(if m.right { 12. } else { -12. }, -4.);
            m.time = RELEASE;
            let release = m.sprite(hand).unwrap();
            assert_eq!(release.at, hand);
            assert_eq!(release.frame, 8);
            assert!(release.trim > 0.);
            m.time = (CONTACT + RELEASE) / 2.;
            let flight = m.sprite(hand).unwrap();
            assert!((8..20).contains(&flight.frame));
            let axis = Vector2::new(flight.angle.cos(), flight.angle.sin());
            let facing = if flight.left { -axis } else { axis };
            let to = center(m.cast.to);
            assert!(facing.dot(to - from) > 0.99 * (to - from).length());
            assert!((flight.at - to).length() < (hand - to).length());
        }
    }

    #[test]
    fn self_casts_never_draw_a_tail_and_failures_never_reach_the_mark() {
        for (case, seed, family, works) in [
            ("mend", 7, Family::Bloodthorn, true),
            ("light", 7, Family::Gravefire, true),
            ("shroud", 7, Family::BlackSun, true),
            ("miss", 21, Family::BlackSun, false),
            ("dark", 418, Family::Gravefire, false),
        ] {
            let (_, f) = play(case, seed);
            let mut m = f.magic.unwrap();
            assert_eq!(Family::of(m.cast.rite), family);
            let hand = center(m.cast.from) + Vector2::new(12., -4.);
            m.time = (RELEASE + CONTACT) / 2.;
            let sprite = m.sprite(hand).unwrap();
            assert!(sprite.frame < 8);
            if !works {
                assert_eq!(sprite.at.x, hand.x);
            }
            m.time = CONTACT;
            assert_eq!(m.sprite(hand).map(|s| s.frame), works.then_some(20));
            m.time = END;
            assert!(m.sprite(hand).is_none());
        }
        let (_, f) = play("study", 7);
        assert!(f.magic.unwrap().sprite(Vector2::ZERO).is_none());
    }

    #[test]
    fn fire_arrives_before_the_step_and_misses_have_no_hit() {
        for (case, seed, hits) in [("fire", 7, 1), ("miss", 21, 0)] {
            let (w, mut f) = play(case, seed);
            let target = f.magic.as_ref().unwrap().cast.subject.unwrap();
            assert_eq!(target.at, w.player().pos.offset(4, 0));
            assert_eq!(w.actor(target.id).pos, w.player().pos.offset(3, 0));
            let frame = |f: &Feedback| f.figure(target.id, &w, Pose::Idle).unwrap();
            assert_eq!(frame(&f).hits, 0);
            assert_eq!(frame(&f).tile, target.at);
            for _ in 0..10 {
                f.tick(0.05);
            }
            assert_eq!(frame(&f).hits, hits);
            assert_eq!(frame(&f).tile, target.at);
            assert_eq!(f.magic.as_ref().unwrap().works(), hits > 0);
            f.start(&w, &[]);
            assert!(f.magic.is_none());
            assert_eq!(frame(&f).tile, w.actor(target.id).pos);
        }
    }

    #[test]
    fn critical_reversal_and_study_are_not_ordinary_casts() {
        for (case, seed, outcome) in [
            ("critical", 92, Outcome::Critical),
            ("dark", 418, Outcome::Miscast(Miscast::Reversed)),
            ("study", 7, Outcome::Learned),
        ] {
            let (_, f) = play(case, seed);
            let m = f.magic.unwrap();
            assert_eq!(m.cast.outcome, outcome);
            assert_eq!(m.payment.is_empty(), case == "study");
            if case == "critical" {
                assert_eq!(m.cast.prices, [Price::Nerve(1)]);
            }
        }
    }

    #[test]
    fn spell_feedback_keeps_the_spell_name_school_and_visible_cells() {
        let (w, mut playback) = play("fire", 7);
        let mut cast = playback.magic.take().unwrap().cast;
        cast.area = vec![cast.from, GridPos::new(1, 46, 43)];
        for (spell, family) in [
            (Spell::WindBlow, Family::BlackSun),
            (Spell::BloodLance, Family::Bloodthorn),
            (Spell::DeathKnell, Family::Gravefire),
        ] {
            cast.spell = Some(spell);
            cast.outcome = Outcome::Success;
            let magic = Magic::start(&w, &cast).unwrap();
            assert_eq!(magic.cast.area, [cast.from]);
            assert_eq!(Family::for_cast(&cast), family);
            assert_eq!(magic.caption, spell.name());
            cast.outcome = Outcome::Learned;
            assert!(result(&cast).contains(spell.name()));
        }
    }

    #[test]
    fn hidden_targets_cannot_direct_the_effect_and_a_new_action_interrupts_it() {
        let (w, mut f) = play("fire", 7);
        let mut cast = f.magic.take().unwrap().cast;
        cast.to = GridPos::new(1, 46, 43);
        f.start(&w, &[Event::Cast(Box::new(cast))]);
        let cast = &f.magic.as_ref().unwrap().cast;
        assert_eq!(cast.from, cast.to);
        assert!(cast.subject.is_none());
        f.start(&w, &[Event::Blocked]);
        assert!(f.magic.is_none());
    }

    #[test]
    fn summoned_ally_rises_on_contact_and_effects_follow_world_time() {
        let (w, mut f) = play("bones", 7);
        let id = w.later().called.unwrap().0;
        assert!(f.figure(id, &w, Pose::Idle).is_none());
        let mut stages = Vec::new();
        for _ in 0..24 {
            if let Some(m) = &f.magic {
                stages.push(m.stage());
            }
            f.tick(1.);
        }
        stages.dedup();
        assert_eq!(
            stages,
            ["gather", "release", "flight", "impact", "beat", "settle"]
        );
        assert!(f.magic.is_none());
        assert!(f.figure(id, &w, Pose::Idle).is_some());
        assert_eq!(durations(&w).next(), Some((Rite::CallTheBones.name(), 90)));
        let (mut w, _) = play("shroud", 7);
        assert_eq!(durations(&w).next(), Some((Rite::Shroud.name(), 55)));
        for _ in 0..55 {
            w.perform(Action::Wait);
        }
        assert!(durations(&w).next().is_none());
    }
}
