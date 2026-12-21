//! Short, interruptible rite playback in map pixels. No timers in the world.
use crate::art::Pose;
use crate::feedback::{center, label, stroke, Figure};
use crate::paint::TILE;
use dungeon_core::fight::Combatant;
use dungeon_core::rite::{Cast, CastOutcome as Outcome, Miscast, Price, RiteId as Rite};
use dungeon_core::{ActorId, GridPos, World};
use godot::classes::{CanvasItem, Font};
use godot::prelude::*;
use std::f32::consts::{PI, TAU};

const RELEASE: f32 = 0.21;
const CONTACT: f32 = 0.46;
const END: f32 = 0.98;
const INK: Color = Color::from_rgba8(25, 13, 37, 255);
const VIOLET: Color = Color::from_rgba8(191, 131, 255, 255);
const ICE: Color = Color::from_rgba8(128, 226, 255, 255);
const BONE: Color = Color::from_rgba8(255, 248, 213, 255);
const GOLD: Color = Color::from_rgba8(255, 201, 88, 255);
const SCARLET: Color = Color::from_rgba8(255, 103, 95, 255);
const JADE: Color = Color::from_rgba8(111, 244, 173, 255);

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
            let d = center(who.at) - center(c.from);
            f.offset = (d / d.length().max(1.) * (6. - 19. * t).max(0.)).round();
        }
        let dest = next.map_or(actor.pos, |s| s.at);
        if !c.fell && t > 0.63 && who.at.is_adjacent(dest) && world.is_visible(dest) {
            f.offset += ((center(dest) - center(who.at)) * ((t - 0.63) / 0.37)).round();
        }
        Some(f)
    }

    fn tint(&self) -> Color {
        if self.study() {
            return GOLD;
        }
        match self.cast.rite {
            Rite::BlackFire | Rite::GraveSight | Rite::BindAWhisperer => VIOLET,
            Rite::BloodMend | Rite::BindTheRisen | Rite::CallTheBones => JADE,
            Rite::RedSight | Rite::BloodRite | Rite::SeverTheThread => SCARLET,
            Rite::WardTheThreshold | Rite::Unseal | Rite::BorrowedStrength => GOLD,
            _ => ICE,
        }
    }

    pub fn ground(&self, c: &mut Gd<CanvasItem>) {
        let rise = (self.time / RELEASE).min(1.);
        let at = center(self.cast.from) + Vector2::DOWN * 13.;
        let tint = if self.cast.outcome == Outcome::Critical {
            GOLD
        } else {
            self.tint()
        };
        let r = 9. + rise * 7. + self.progress() * 5.;
        seal(c, at, r, self.time * 2., tint, 1. - self.progress());
    }

    pub fn draw(&self, c: &mut Gd<CanvasItem>, font: &Gd<Font>) {
        let cast = &self.cast;
        let from = center(cast.from);
        let hand = from + Vector2::new(if self.right { 12. } else { -12. }, -4.);
        let to = center(cast.to);
        let tint = self.tint();
        let phase = ((self.time - RELEASE) / (CONTACT - RELEASE)).clamp(0., 1.);
        let t = self.progress();
        let bad = matches!(cast.outcome, Outcome::Miscast(_) | Outcome::LostScroll);
        let color = if bad {
            SCARLET
        } else if cast.outcome == Outcome::Critical {
            GOLD
        } else {
            tint
        };
        if self.time < RELEASE {
            let f = self.time / RELEASE;
            for n in 0..6 {
                let v = ray(n, 6, f * 1.4);
                let a = hand + v * (13. - 9. * f);
                stroke(c, a, a + v * 2., tint, 1.);
            }
            jewel(c, hand, 1. + 3. * f, tint);
        } else if self.time < CONTACT {
            if self.study() {
                scroll(c, hand, phase);
            } else if !self.works() {
                burst(c, hand, phase, if bad { SCARLET } else { tint }, 9.);
            } else if cast.from != cast.to {
                trail(c, hand, to, phase, tint, cast.rite == Rite::BlackFire);
            } else {
                let aim = from + Vector2::UP * 19.;
                let p = hand + (aim - hand) * phase + Vector2::UP * (phase * PI).sin() * 5.;
                jewel(c, p, 4., tint);
                burst(c, p, phase * 0.6, tint, 10.);
            }
        } else {
            let at = if self.works() { to } else { from };
            if self.works() {
                effect(c, cast.rite, at, t, tint);
                if cast.outcome == Outcome::Critical {
                    burst(c, at, t, GOLD, 27.);
                }
            } else if self.study() {
                burst(c, hand, t, color, 18.);
            } else if bad {
                burst(c, from, 1. - t, SCARLET, 23.);
                if t < 0.6 {
                    for side in [-1., 1.] {
                        let v = Vector2::new(6. * side, 7.);
                        stroke(c, hand - v, hand + v, SCARLET, 2.);
                    }
                }
            }
            // Keep the outcome away from the caster and its cost caption.
            let y = if at.y > from.y { 31. } else { -24. };
            let ink = if !self.works() && !self.study() {
                SCARLET
            } else {
                color
            };
            label(
                c,
                font,
                at + Vector2::DOWN * (y - (2. * t).round()),
                &self.caption,
                ink,
            );
        }
        if !self.payment.is_empty() && self.time >= RELEASE {
            let below_target = self.works() && to.y > from.y;
            let y = if below_target { -24. } else { 32. };
            label(c, font, from + Vector2::DOWN * y, &self.payment, SCARLET);
        }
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
        Outcome::Learned => format!("{} · {}", w.learned, c.rite.name()),
        Outcome::KeptScroll => w.kept.clone(),
        Outcome::LostScroll => w.lost.clone(),
        Outcome::Success | Outcome::Critical => {
            let what = match c.rite {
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
            };
            if c.outcome == Outcome::Critical {
                format!("{} · {what}", combat.critical)
            } else {
                what.to_string()
            }
        }
    }
}

fn ray(n: i32, count: i32, spin: f32) -> Vector2 {
    let a = TAU * n as f32 / count as f32 + spin;
    Vector2::new(a.cos(), a.sin())
}

fn fade(mut tint: Color, alpha: f32) -> Color {
    tint.a *= alpha.clamp(0., 1.);
    tint
}

// Six broken arcs and diamonds on the ground, foreshortened to match the tiles.
fn seal(c: &mut Gd<CanvasItem>, at: Vector2, r: f32, spin: f32, tint: Color, alpha: f32) {
    let ellipse = |i| at + ray(i, 36, spin) * Vector2::new(r, r * 0.32);
    for i in 0..36 {
        let p = ellipse(i).round();
        if i % 6 == 0 {
            c.draw_rect(
                Rect2::new(p - Vector2::ONE, Vector2::splat(2.)),
                fade(BONE, alpha),
            );
        } else if i % 6 != 5 {
            c.draw_line_ex(p, ellipse(i + 1).round(), fade(tint, alpha))
                .width(1.2)
                .done();
        }
    }
}

fn jewel(c: &mut Gd<CanvasItem>, p: Vector2, r: f32, tint: Color) {
    let p = p.round();
    c.draw_circle(p, r * 2.2, fade(tint, 0.17));
    c.draw_circle(p, r + 1., INK);
    c.draw_circle(p, r, tint);
    c.draw_circle(p, r * 0.57, if tint == VIOLET { INK } else { BONE });
    c.draw_rect(Rect2::new(p - Vector2::ONE, Vector2::splat(1.5)), BONE);
}

fn burst(c: &mut Gd<CanvasItem>, p: Vector2, t: f32, tint: Color, reach: f32) {
    let near = (1. - (1. - t).powi(2)) * reach;
    for n in 0..12 {
        let v = ray(n, 12, 0.24) * if n % 2 == 0 { 1. } else { 0.72 };
        let a = p + v * near;
        let b = a + v * (1. - t) * 7.;
        if (b - a).length() > 0.85 {
            stroke(c, a, b, if n % 3 == 0 { BONE } else { tint }, 1.3);
        }
    }
}

fn trail(c: &mut Gd<CanvasItem>, from: Vector2, to: Vector2, phase: f32, tint: Color, fire: bool) {
    let line = to - from;
    let length = line.length().max(1.);
    let side = Vector2::new(-line.y, line.x) / length;
    let head = phase * length;
    let tail = head.min(if fire { 56. } else { 35. });
    let point = |f: f32| {
        let t = (head - tail * f) / length;
        from + line * t
            + side * (t * PI).sin() * 4.
            + Vector2::UP * f * (5. + (t * 29. - phase * 7.).sin() * 3.)
    };
    // Overlapping beads keep the dark core continuous, even on diagonals.
    for n in (1..=36).rev() {
        let u = n as f32 / 36.;
        let p = point(u);
        let width = 1. + (1. - u) * if fire { 4. } else { 1. };
        if fire {
            c.draw_circle(p.round(), width + 2., fade(tint, 0.12));
            c.draw_circle(p.round(), width, INK);
            if n % 5 == 0 {
                flame(
                    c,
                    p,
                    (n as f32 + phase * 14.).sin() * 3.,
                    width * 2.7,
                    1. - u * 0.6,
                );
            }
        }
        c.draw_circle(p.round(), width * 0.5, tint);
    }
    jewel(c, point(0.), if fire { 5. } else { 3. }, tint);
}

// A curling tongue of fire with a dark heart and one rising ember. Keeping
// the smallest step a pixel wide avoids degenerate faces as the flame dies.
fn flame(c: &mut Gd<CanvasItem>, at: Vector2, bend: f32, height: f32, alpha: f32) {
    if height < 1. {
        return;
    }
    for row in 0..height.ceil() as i32 {
        let f = row as f32 / height;
        let p = (at + Vector2::new((f * 4.6).sin() * bend, -row as f32)).round();
        let r = ((1. - f) * height * 0.2).round().min(3.);
        c.draw_rect(
            Rect2::new(p - Vector2::RIGHT * r, Vector2::new(1. + r * 2., 1.)),
            fade(VIOLET, alpha),
        );
        if r >= 1. {
            c.draw_rect(
                Rect2::new(p - Vector2::RIGHT * (r - 1.), Vector2::new(r * 2. - 1., 1.)),
                fade(INK, alpha),
            );
        }
    }
    let spark = (at + Vector2::new(-bend, height * -1.3 - 1.)).round();
    c.draw_rect(Rect2::new(spark, Vector2::ONE), fade(BONE, alpha));
}

fn scroll(c: &mut Gd<CanvasItem>, p: Vector2, phase: f32) {
    let w = 3. + (phase * 3.).round();
    c.draw_rect(
        Rect2::new(p - Vector2::new(w, 5.), Vector2::new(2. * w, 10.)),
        BONE,
    );
    for y in [-5., 5.] {
        stroke(
            c,
            p + Vector2::new(-w - 1., y),
            p + Vector2::new(w + 1., y),
            GOLD,
            1.,
        );
    }
    for y in [-2., 0., 2.] {
        c.draw_line(
            p + Vector2::new(-w + 1., y),
            p + Vector2::new(w - 2., y),
            INK,
        );
    }
}

fn effect(c: &mut Gd<CanvasItem>, rite: Rite, at: Vector2, t: f32, tint: Color) {
    let rise = 1. - (1. - t).powi(2);
    let alpha = (1. - t) * 1.6;
    let up = Vector2::UP;
    match rite {
        Rite::BlackFire => {
            burst(c, at, t, VIOLET, 19.);
            for n in -3i32..=3 {
                let x = n as f32;
                let p = at + Vector2::new(x * 3., 12. - 19. * rise);
                let high = (18. - x.abs() * 3. + (x * 7. + t * 20.).sin() * 4.) * (1. - t);
                flame(c, p, (x + t * 10.).sin() * 2., high, alpha);
            }
        }
        Rite::CorpseLight | Rite::TheLongSleep | Rite::BloodRite => {
            let r = 5. + rise * 48.;
            c.draw_circle(at, r, fade(tint, 0.12 * alpha));
            c.draw_circle_ex(at, r, fade(tint, alpha))
                .filled(false)
                .width(1.5)
                .done();
            burst(c, at, t, tint, 32.);
            if rite == Rite::CorpseLight {
                jewel(c, at + up * 15., 4. * (1. - t), tint);
            }
        }
        Rite::BloodMend | Rite::BorrowedStrength => {
            for n in 0..5 {
                let p = at
                    + Vector2::new(
                        (n as f32 * 2.4).sin() * 12.,
                        13. - t * 28. - (n % 3) as f32 * 5.,
                    );
                let d = 2.6 * (1. - t * t);
                if d > 0.6 {
                    stroke(c, p - up * d, p + up * d, tint, 1.3);
                    let across = if rite == Rite::BloodMend { d } else { d * 1.6 };
                    let top = if rite == Rite::BloodMend {
                        p
                    } else {
                        p + up * d
                    };
                    for sign in [-1., 1.] {
                        stroke(c, top, p + Vector2::RIGHT * across * sign, tint, 1.3);
                    }
                }
            }
        }
        Rite::RedSight | Rite::GraveSight | Rite::NameTheDead => {
            let p = at + up * 13.;
            let w = Vector2::RIGHT * 10.;
            let h = up * (PI * t).sin() * 5.;
            for side in [-1., 1.] {
                stroke(c, p - w, p + h * side, tint, 1.);
                stroke(c, p + w, p + h * side, tint, 1.);
            }
            jewel(c, p, 2., tint);
        }
        Rite::WardTheThreshold | Rite::Unseal | Rite::SeverTheThread => {
            for side in [-1., 1.] {
                let offset = if rite == Rite::WardTheThreshold {
                    10. * (1. - rise)
                } else {
                    14. * rise
                };
                let p = at + Vector2::RIGHT * offset * side;
                stroke(c, p - up * 9., p + up * 9., tint, 2.);
                for sign in [-1., 1.] {
                    let end = p + up * 9. * sign;
                    stroke(c, end, end + Vector2::RIGHT * 4. * side, tint, 1.);
                }
            }
            burst(c, at, t, tint, 14.);
        }
        Rite::Shroud | Rite::BindAWhisperer | Rite::SpeakWithTheDead => {
            for n in 0..14 {
                let path = |f: f32| {
                    let v = ray(n, 14, f * 4.);
                    at + Vector2::new(v.x * (16. - f * 6.), 12. + v.y * 8. - f * 30.)
                };
                let p = path(t).round();
                c.draw_line_ex(p, path(t - 0.18).round(), fade(tint, alpha * 0.42))
                    .width(2.)
                    .done();
                c.draw_rect(Rect2::new(p, Vector2::ONE), fade(BONE, alpha));
            }
        }
        Rite::StillTheRestless | Rite::CallTheBones | Rite::BindTheRisen => {
            let descent = rite == Rite::StillTheRestless;
            let y = if descent {
                26. * rise - 14.
            } else {
                13. - rise * 28.
            };
            seal(c, at + Vector2::DOWN * y, 13., t * 3., tint, alpha);
            for n in 0..6 {
                let x = ray(n, 6, t * 1.7);
                let p = at + Vector2::new(x.x * 13., y + x.y * 6.);
                let tip = p + up * if descent { 4. } else { -5. };
                c.draw_line_ex(p.round(), tip.round(), fade(tint, alpha))
                    .width(1.2)
                    .done();
            }
        }
    }
}

// These marks follow the active effects. Loading, expiry and crossing a
// level need no special handling and no animation state survives a save.
pub fn durations(w: &World) -> impl Iterator<Item = (&'static str, u64)> {
    let s = w.sorcery();
    let l = w.later();
    let now = w.turn();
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
        (Rite::BorrowedStrength.name(), l.strong_until),
        (
            dungeon_core::hints::words().magic.darkness.as_str(),
            s.dark_until,
        ),
    ]
    .into_iter()
    .filter(move |(_, until)| *until > now)
    .map(move |(name, until)| (name, until - now))
}

pub fn veil(c: &mut Gd<CanvasItem>, at: Vector2, time: f32) {
    for n in 0..12 {
        let a = ray(n, 12, time * 1.8);
        let p = at + Vector2::new(a.x * 15., a.y * 7. + (time * 2. + a.x).sin() * 5.);
        c.draw_line_ex(p.round(), (p + Vector2::UP * 5.).round(), fade(ICE, 0.45))
            .width(1.3)
            .done();
    }
}

pub fn ally_mark(c: &mut Gd<CanvasItem>, w: &World, id: ActorId, at: Vector2) {
    if [w.later().called, w.sorcery().bound_dead]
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
