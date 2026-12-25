//! Short, interruptible playback of one already-resolved action.
//! These snapshots never own actions or advance the simulation.
use dungeon_core::fight::{Combatant, Impact, Strike};
use dungeon_core::wound::Severity;
use dungeon_core::{ActorId, Blow, Event, GridPos, ItemId, ItemKind, World};
use godot::classes::{CanvasItem, Font};
use godot::prelude::*;
use std::collections::VecDeque;

use crate::art::{Art, Pose};
use crate::magic::Magic;
use crate::paint::TILE;

#[derive(Default)]
pub struct Feedback {
    pub magic: Option<Magic>,
    strikes: Vec<Strike>,
    throws: VecDeque<Throw>,
    index: usize,
    elapsed: f32,
    /// Keep a direct attack facing its foe through the reply. A new
    /// action always takes its facing from the simulation again.
    player_right: Option<bool>,
}

pub struct Figure {
    pub tile: GridPos,
    pub offset: Vector2,
    pub pose: Pose,
    pub right: bool,
    pub hits: u32,
}

pub(crate) fn center(p: GridPos) -> Vector2 {
    (Vector2::new(p.x as f32, p.y as f32) + Vector2::splat(0.5)) * TILE
}

struct Throw {
    // Keep the order among attacks without assigning a combat roll to dread.
    after_strikes: usize,
    actor: ActorId,
    from: GridPos,
    to: GridPos,
    item: Option<ItemId>,
    bone: bool,
}

impl Throw {
    const FLIGHT: f32 = 0.28;
    const IMPACT: f32 = 0.16;

    fn position(&self, world: &World, t: f32) -> Option<Vector2> {
        let start = center(self.from);
        let at = start + (center(self.to) - start) * t + Vector2::UP * (36. * t * (1. - t));
        let cell = (at / TILE).floor();
        world
            .is_visible(GridPos::new(self.to.level, cell.x as i32, cell.y as i32))
            .then_some(at.round())
    }

    fn draw(&self, c: &mut Gd<CanvasItem>, world: &World, art: &Art, elapsed: f32) {
        const GLOW: Color = Color::from_rgba8(143, 255, 226, 255);
        if elapsed >= Self::FLIGHT {
            burst(
                c,
                center(self.to),
                GLOW,
                (elapsed - Self::FLIGHT) / Self::IMPACT,
                1.4,
            );
            return;
        }
        let t = elapsed / Self::FLIGHT;
        let Some(at) = self.position(world, t) else {
            return;
        };
        if let Some(tail) = self.position(world, (t - 0.1).max(0.)) {
            stroke(c, tail, at, GLOW, 1.5);
        }
        c.draw_set_transform_ex(at)
            .rotation(t * std::f32::consts::TAU)
            .done();
        let area = Rect2::new(Vector2::splat(-9.), Vector2::splat(18.));
        if !self
            .item
            .is_some_and(|id| art.inventory_item(c, world.item(id), area))
        {
            if self.bone {
                stroke(c, Vector2::new(-6., 0.), Vector2::new(6., 0.), IVORY, 2.);
                for x in [-6., 6.] {
                    stroke(c, Vector2::new(x, -1.5), Vector2::new(x, 1.5), IVORY, 2.5);
                }
            } else {
                c.draw_circle(Vector2::ZERO, 5., Color::from_rgba8(56, 51, 69, 255));
                c.draw_circle(
                    Vector2::new(-1., -1.),
                    3.5,
                    Color::from_rgba8(168, 157, 160, 255),
                );
                c.draw_circle(Vector2::new(-2., -3.), 1.5, IVORY);
            }
        }
        c.draw_set_transform(Vector2::ZERO);
    }
}

fn direction(s: Strike) -> Vector2 {
    if s.attacker.visible && s.defender.visible {
        let v = center(s.defender.at) - center(s.attacker.at);
        v / v.length().max(1.)
    } else {
        Vector2::ZERO
    }
}

fn windup(s: Strike) -> f32 {
    match s.blow {
        b if b.is_shot() => 0.24,
        // The throw has been shown already.
        Blow::Move(m) if m.flies() => 0.04,
        Blow::Move(m) if m.rule().time >= 150 || m.rule().commits => 0.18,
        Blow::Heavy => 0.18,
        _ => 0.10,
    }
}

fn recovery(s: Strike, crowd: bool) -> f32 {
    match s.impact {
        Impact::Fell | Impact::Mortal(_) => 0.36,
        Impact::Wound(..) | Impact::Graze(_) => 0.34,
        _ if crowd => 0.24,
        _ => 0.29,
    }
}

impl Feedback {
    pub fn start(&mut self, world: &World, events: &[Event]) {
        self.magic = None;
        self.strikes.clear();
        self.throws.clear();
        self.index = 0;
        self.elapsed = 0.;
        self.player_right = None;
        for event in events {
            if let Event::Cast(cast) = event {
                self.magic = Magic::start(world, cast);
            }
            if let Event::Hurled {
                actor,
                from,
                to,
                item,
                bone,
            } = *event
            {
                if world.is_visible(from) && world.is_visible(to) {
                    self.throws.push_back(Throw {
                        after_strikes: self.strikes.len(),
                        actor,
                        from,
                        to,
                        item,
                        bone,
                    });
                }
            }
            if let Event::Strike(strike) = event {
                let mut s = *strike;
                for who in [&mut s.attacker, &mut s.defender] {
                    who.visible &= world.is_visible(who.at);
                }
                if s.attacker.visible || s.defender.visible {
                    self.strikes.push(s);
                }
            }
        }
    }

    pub fn tick(&mut self, delta: f32) {
        if let Some(magic) = &mut self.magic {
            if magic.finished(delta) {
                self.magic = None;
            }
            return;
        }
        if self.throwing().is_some() {
            self.elapsed += delta.min(0.05);
            if self.elapsed >= Throw::FLIGHT + Throw::IMPACT {
                self.throws.pop_front();
                self.elapsed = 0.;
            }
            return;
        }
        let Some(s) = self.current() else { return };
        if s.attacker.id == ActorId::PLAYER && direction(s).x != 0. {
            self.player_right = Some(s.defender.at.x > s.attacker.at.x);
        }
        // A slow frame should never swallow an entire attack.
        self.elapsed += delta.min(0.05);
        if self.elapsed >= windup(s) + recovery(s, self.strikes.len() > 2) {
            self.index += 1;
            self.elapsed = 0.;
        }
    }

    fn current(&self) -> Option<Strike> {
        self.strikes.get(self.index).copied()
    }

    fn throwing(&self) -> Option<&Throw> {
        self.throws
            .front()
            .filter(|h| h.after_strikes == self.index)
    }

    // The simulation already put it at the looter's feet. Keep it off
    // the floor while its throw is queued or still in flight.
    pub fn airborne(&self, id: ItemId) -> bool {
        self.throws.iter().enumerate().any(|(i, h)| {
            h.item == Some(id)
                && (i > 0 || h.after_strikes > self.index || self.elapsed < Throw::FLIGHT)
        })
    }

    // Negative during approach, zero at contact, one on the last frame.
    fn phase(&self, s: Strike) -> f32 {
        let t = self.elapsed - windup(s);
        if t < 0. {
            t / windup(s)
        } else {
            t / recovery(s, self.strikes.len() > 2)
        }
    }

    /// The first pending appearance is the state before any later hits,
    /// deaths or movement. The world may already be several blows ahead.
    fn pending(&self, id: ActorId) -> Option<Combatant> {
        self.strikes[self.index..]
            .iter()
            .flat_map(|s| [s.attacker, s.defender])
            .find(|who| who.id == id && who.visible)
    }

    pub fn falling_at(&self, tile: GridPos) -> bool {
        self.magic.as_ref().is_some_and(|m| m.falling_at(tile))
            || self.strikes[self.index..]
                .iter()
                .any(|s| s.defender.at == tile && s.defender.visible && s.impact == Impact::Fell)
    }

    pub fn figure(&self, id: ActorId, world: &World, rest: Pose) -> Option<Figure> {
        let actor = world.actor(id);
        let pending = self.pending(id);
        if let Some(magic) = &self.magic {
            if magic.affects(id) {
                return magic.figure(id, world, rest, pending);
            }
        }
        if !actor.alive && pending.is_none() && id != ActorId::PLAYER {
            return None;
        }
        let mut f = Figure {
            tile: pending.map_or(actor.pos, |who| who.at),
            offset: Vector2::ZERO,
            right: if id == ActorId::PLAYER {
                self.player_right.unwrap_or(actor.facing_right)
            } else {
                actor.facing_right
            },
            pose: if id == ActorId::PLAYER && pending.is_some() {
                Pose::Idle
            } else {
                rest
            },
            hits: pending.map_or(actor.hits_taken, |who| who.hits_taken),
        };
        if self.magic.is_some() {
            return Some(f);
        }
        if let Some(h) = self.throwing() {
            if id == h.actor && self.elapsed < Throw::FLIGHT {
                f.pose = Pose::Strike;
                if f.tile.x != h.to.x {
                    f.right = f.tile.x < h.to.x;
                }
            }
            return Some(f);
        }
        let Some(s) = self.current() else {
            return Some(f);
        };
        if id != s.attacker.id && id != s.defender.id {
            return Some(f);
        }
        let t = self.phase(s);
        let d = direction(s);
        if id == s.attacker.id && s.attacker.visible {
            if d.x != 0. {
                f.right = d.x > 0.;
            }
            // The strike strips extend the weapon sideways. For a vertical
            // blow keep it upright and let the lunge and trail give the line.
            if t < 0.50 && d.x != 0. {
                f.pose = Pose::Strike;
            }
            let reach = match s.blow {
                Blow::Heavy => 8.,
                b if b.is_shot() => 0.,
                Blow::Move(m) if m.flies() => 0.,
                Blow::Move(_) => 8.,
                _ => 5.,
            };
            let lunge = if t < 0. {
                1. + t
            } else {
                (1. - t * 1.9).max(0.)
            };
            f.offset = (d * reach * lunge).round();
        } else if id == s.defender.id && s.defender.visible && t >= 0. {
            let recoil = match s.impact {
                Impact::Miss | Impact::Fumble => 0.,
                Impact::Deflected | Impact::Held => 1.,
                Impact::Graze(_) | Impact::Freed => 3.,
                Impact::Fell | Impact::Mortal(_) => {
                    if s.impact == Impact::Fell {
                        f.hits = 0;
                    }
                    if t > 0.45 {
                        f.pose = Pose::Fallen;
                    }
                    7.
                }
                Impact::Hit(n) => {
                    f.hits += n;
                    if n > 1 || s.critical {
                        6.
                    } else {
                        4.
                    }
                }
                Impact::Wound(..) => 6.,
            };
            let away = if s.attacker.visible { d } else { Vector2::UP };
            f.offset = (away * recoil * (1. - t * 1.5).max(0.)).round();
        }
        // Ease the last step out of a shot or parting blow. Never follow
        // a retreat into darkness or interpolate through intervening walls.
        if t > 0.55
            && pending.is_some()
            && actor.alive
            && actor.pos != f.tile
            && actor.pos.is_adjacent(f.tile)
            && world.is_visible(actor.pos)
            && !self.strikes[self.index + 1..]
                .iter()
                .any(|next| next.attacker.id == id || next.defender.id == id)
        {
            f.offset += ((center(actor.pos) - center(f.tile)) * ((t - 0.55) / 0.45)).round();
        }
        Some(f)
    }

    pub fn sample(&self) -> String {
        if self.magic.is_some() {
            return String::new();
        }
        if self.throwing().is_some() {
            return if self.elapsed < Throw::FLIGHT {
                "hurl flight".into()
            } else {
                "hurl contact".into()
            };
        }
        let Some(s) = self.current() else {
            return String::new();
        };
        let t = self.phase(s);
        let stage = if t < -0.55 {
            "start"
        } else if t < 0. {
            "flight"
        } else if t < 0.45 {
            "contact"
        } else {
            "settle"
        };
        format!(
            "{} {} {} {} {:?}",
            self.index + 1,
            stage,
            s.attacker.id.0,
            s.defender.id.0,
            s.impact
        )
    }

    pub fn draw(&self, c: &mut Gd<CanvasItem>, font: &Gd<Font>, world: &World, art: &Art) {
        if let Some(magic) = &self.magic {
            magic.draw(c, font, art);
            return;
        }
        if let Some(h) = self.throwing() {
            h.draw(c, world, art, self.elapsed);
            return;
        }
        let Some(s) = self.current() else { return };
        let t = self.phase(s);
        let from = center(s.attacker.at);
        let to = center(s.defender.at);
        let d = direction(s);
        let across = Vector2::new(-d.y, d.x);
        if s.attacker.visible {
            // A gold chevron at the attacker's feet, distinct from selection.
            let feet = from + Vector2::new(0., 15.);
            for x in [-4., 4.] {
                stroke(
                    c,
                    feet + Vector2::new(x, 0.),
                    feet + Vector2::new(0., 3.),
                    GOLD,
                    1.5,
                );
            }
        }
        if !s.defender.visible {
            return;
        }
        let missed = matches!(s.impact, Impact::Miss | Impact::Fumble);
        let contact = to - d * 8. + if missed { across * 11. } else { Vector2::ZERO };
        let flown = matches!(s.blow, Blow::Move(m) if m.flies());
        if s.attacker.visible && t < 0.3 && !flown {
            if s.blow.is_shot() {
                let flight = (1. + t).min(1.);
                let tip = from + d * 10. + (contact - from - d * 10.) * flight;
                let shot = (s.attacker.id == ActorId::PLAYER)
                    .then(|| world.wielded().1.ammunition())
                    .flatten();
                if shot == Some(ItemKind::SlingStones) {
                    // A stone, and the air it has just left.
                    stroke(c, tip - d * 9., tip, MIST, 1.);
                    c.draw_circle(tip, 2.5, IVORY);
                } else {
                    // A bolt is shorter than an arrow.
                    let long = if shot == Some(ItemKind::Bolts) {
                        9.
                    } else {
                        15.
                    };
                    let tail = tip - d * long;
                    stroke(c, tail, tip, GOLD, 1.);
                    for side in [-1., 1.] {
                        stroke(c, tip - d * 4. + across * side * 2., tip, IVORY, 1.);
                        stroke(
                            c,
                            tail - d * 3. + across * side * 2.,
                            tail + d * 2.,
                            GOLD,
                            1.,
                        );
                    }
                }
            } else if t > -0.75 {
                let edge = if missed { MIST } else { IVORY };
                let start = from + d * 7.;
                let end = start + (contact - start) * (1. + t).min(1.);
                if s.blow == Blow::Reach
                    || matches!(s.blow, Blow::Move(m) if m.thrusts())
                    || (s.attacker.id == ActorId::PLAYER && world.wielded().1.tiles() > 1)
                {
                    stroke(c, start, end, GOLD, 1.);
                    stroke(c, end - d * 5., end, edge, 2.);
                } else {
                    let sweep = if d.x < 0. { -across } else { across };
                    let r = match s.blow {
                        Blow::Heavy | Blow::Move(_) => 16.,
                        _ => 11.,
                    };
                    slash(c, end + sweep * (t * r), d, sweep, r, edge);
                }
            }
        }
        if t < 0. {
            return;
        }
        let (words, color) = caption(s);
        if t < 0.65 && !missed {
            sparks(c, contact, color, t, s.impact);
        }
        // Fumbling belongs to the attacker. Keep a crowded centre tile
        // clear by putting the looter's caption below their feet.
        let who = if s.impact == Impact::Fumble && s.attacker.visible {
            s.attacker
        } else {
            s.defender
        };
        let below = if who.id == ActorId::PLAYER {
            !s.attacker.visible || s.attacker.at.y <= who.at.y
        } else {
            who.at.y > world.player().pos.y
        };
        let y = if below { 31. } else { -24. } - (t * 2.).round();
        label(
            c,
            font,
            center(who.at) + Vector2::new(0., y),
            &words,
            color,
            24,
        );
    }
}

pub(crate) fn label(
    c: &mut Gd<CanvasItem>,
    font: &Gd<Font>,
    at: Vector2,
    words: &str,
    color: Color,
    size: i32,
) {
    // Draw at twice the resolution of the sprites so small letter
    // shapes survive both the normal zoom and the close-up view.
    let width = font.get_string_size_ex(words).font_size(size).done().x;
    let base = at + Vector2::new((-width / 4.).round(), 0.);
    c.draw_set_transform_ex(base)
        .scale(Vector2::splat(0.5))
        .done();
    let panel = Rect2::new(
        Vector2::new(-6., -(size as f32 * 0.8).round()),
        Vector2::new(width.ceil() + 12., size as f32),
    );
    c.draw_rect(panel, Color::from_rgba8(17, 15, 17, 230));
    c.draw_string_ex(font, Vector2::ZERO, words)
        .font_size(size)
        .modulate(color)
        .done();
    c.draw_set_transform(Vector2::ZERO);
}

const GOLD: Color = Color::from_rgba8(255, 197, 89, 255);
const IVORY: Color = Color::from_rgba8(255, 246, 202, 255);
const MIST: Color = Color::from_rgba8(195, 216, 216, 255);
const BLOOD: Color = Color::from_rgba8(255, 127, 100, 255);
const STEEL: Color = Color::from_rgba8(133, 225, 255, 255);

fn caption(s: Strike) -> (String, Color) {
    let w = &dungeon_core::hints::words().combat;
    match s.impact {
        Impact::Miss => (w.miss.clone(), MIST),
        Impact::Fumble => (w.fumble.clone(), MIST),
        Impact::Deflected => (w.deflected.clone(), STEEL),
        Impact::Hit(_) if s.critical => (w.critical.clone(), GOLD),
        Impact::Hit(n) if n > 1 => (w.hard.clone(), GOLD),
        Impact::Hit(_) => (w.hit.clone(), IVORY),
        Impact::Fell => (w.fell.clone(), BLOOD),
        Impact::Held => (w.held.clone(), GOLD),
        Impact::Freed => (w.freed.clone(), STEEL),
        Impact::Graze(n) => (w.graze.replace("{n}", &n.to_string()), GOLD),
        Impact::Wound(place, Severity::Light) => {
            (w.light.replace("{location}", place.name()), BLOOD)
        }
        Impact::Wound(place, Severity::Serious) => {
            (w.serious.replace("{location}", place.name()), BLOOD)
        }
        Impact::Mortal(place) => (w.mortal.replace("{location}", place.name()), BLOOD),
    }
}

pub(crate) fn stroke(c: &mut Gd<CanvasItem>, a: Vector2, b: Vector2, color: Color, width: f32) {
    let (a, b) = (a.round(), b.round());
    c.draw_line_ex(a, b, Color::from_rgba8(37, 22, 21, 215))
        .width(width + 1.5)
        .done();
    c.draw_line_ex(a, b, color).width(width).done();
}

// Two nested crescents. Both taper back towards the hand.
fn slash(c: &mut Gd<CanvasItem>, tip: Vector2, d: Vector2, side: Vector2, r: f32, edge: Color) {
    let rim = if edge == MIST {
        Color::from_rgba8(95, 133, 152, 255)
    } else {
        GOLD
    };
    for (width, color) in [(1., rim), (0.72, edge)] {
        let v = d * r;
        let h = side * r;
        let points = [
            tip - v - h,
            tip - v * 0.45 - h * (0.7 + width * 0.18),
            tip - v * (0.22 - width * 0.14) - h * 0.56,
            tip + v * (0.18 * width) + h * 0.12,
            tip - v * 0.32 - h * 0.42,
        ];
        c.draw_colored_polygon(&PackedVector2Array::from(&points[..]), color);
    }
}

fn sparks(c: &mut Gd<CanvasItem>, p: Vector2, color: Color, t: f32, result: Impact) {
    let scale = match result {
        Impact::Graze(_) | Impact::Held => 0.6,
        Impact::Fell | Impact::Mortal(_) => 1.5,
        Impact::Deflected => {
            c.draw_circle_ex(p.round(), 3. + t * 9., STEEL)
                .filled(false)
                .width(1.5)
                .done();
            1.2
        }
        _ => 1.,
    };
    burst(c, p, color, t, scale);
}

fn burst(c: &mut Gd<CanvasItem>, p: Vector2, color: Color, t: f32, scale: f32) {
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4 + 0.28;
        let v = Vector2::new(angle.cos(), angle.sin()) * scale;
        let r = if i % 2 == 0 { 7. } else { 4. };
        let a = p + v * (1. + 12. * t);
        let b = p + v * (r + 4. * t);
        if (b - a).length() > 0.7 && (b - a).dot(v) > 0. {
            stroke(c, a, b, color, 1.5);
        }
    }
    if t < 0.22 {
        c.draw_circle(p.round(), 2.5, IVORY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qa::combat_arena;
    use dungeon_core::{Action, Interaction, InteractionTarget, ItemKind, ItemLocation};

    fn attack(w: &mut World, dx: i32, blow: Blow) -> (ActorId, Vec<Event>) {
        let foe = w.actor_at(w.player().pos.offset(dx, 0)).unwrap();
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(foe),
            Interaction::Attack(blow),
        ));
        (foe, events)
    }

    #[test]
    fn a_hurled_find_arcs_from_its_tile_and_stays_out_of_the_fog() {
        let mut world = combat_arena("bow", 7).unwrap();
        let to = world.player().pos;
        let actor = world
            .spawn_actor(dungeon_core::ActorKind::Poltergeist, to.offset(-1, 0))
            .unwrap();
        let from = to.offset(4, 0);
        let ring = world
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(to))
            .unwrap();
        let other = world
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(to))
            .unwrap();
        let hurl = |from, to| Event::Hurled {
            actor,
            from,
            to,
            item: Some(ring),
            bone: false,
        };
        let mut f = Feedback::default();
        let dark = GridPos::new(1, to.x, to.y);
        f.start(&world, &[hurl(dark, to), hurl(from, dark)]);
        assert!(f.throwing().is_none());
        f.start(&world, &[hurl(from, to)]);
        let h = f.throwing().unwrap();
        assert_eq!(h.position(&world, 0.), Some(center(from)));
        assert_eq!(
            h.position(&world, 0.5),
            Some(center(to.offset(2, 0)) + Vector2::UP * 9.)
        );
        assert_eq!(h.position(&world, 1.), Some(center(to)));
        assert_eq!(f.sample(), "hurl flight");
        assert!(f.airborne(ring));
        assert!(!f.airborne(other));
        let ghost = f.figure(actor, &world, Pose::Idle).unwrap();
        assert_eq!((ghost.pose, ghost.right), (Pose::Strike, true));
        for _ in 0..6 {
            f.tick(0.05);
        }
        assert_eq!(f.sample(), "hurl contact");
        assert!(!f.airborne(ring));
        assert_eq!(
            f.figure(actor, &world, Pose::Idle).unwrap().pose,
            Pose::Idle
        );
        for _ in 0..3 {
            f.tick(0.05);
        }
        assert!(f.throwing().is_none());
        f.start(&world, &[hurl(from, to)]);
        f.start(&world, &[]);
        assert!(f.throwing().is_none());
        assert!(!f.airborne(ring));
    }

    #[test]
    fn only_the_current_attacker_strikes_and_turns() {
        let mut world = combat_arena("duel", 7).unwrap();
        let mut f = Feedback::default();
        let (foe, events) = attack(&mut world, -1, Blow::Strike);
        f.start(&world, &events);
        let looter = f.figure(ActorId::PLAYER, &world, Pose::Idle).unwrap();
        assert_eq!((looter.pose, looter.right), (Pose::Strike, false));
        assert!(world.player().facing_right);
        let walker = f.figure(foe, &world, Pose::Idle).unwrap();
        assert_eq!((walker.pose, walker.hits), (Pose::Idle, 0));
        for _ in 0..8 {
            f.tick(0.05);
        }
        let reply = f.figure(foe, &world, Pose::Idle).unwrap();
        assert!(!f.figure(ActorId::PLAYER, &world, Pose::Idle).unwrap().right);
        assert_eq!(
            (reply.pose, reply.right, reply.hits),
            (Pose::Strike, true, 1)
        );
        f.start(&world, &[]);
        assert!(f.current().is_none());
        assert_eq!(f.figure(foe, &world, Pose::Idle).unwrap().pose, Pose::Idle);
    }

    #[test]
    fn the_arrow_lands_before_the_warden_steps_and_a_fallen_foe_leaves_remains() {
        let mut world = combat_arena("bow", 7).unwrap();
        let mut f = Feedback::default();
        let (id, events) = attack(&mut world, 5, Blow::Shot);
        f.start(&world, &events);
        for _ in 0..5 {
            f.tick(0.05);
        }
        let shot = f.figure(id, &world, Pose::Idle).unwrap();
        assert_eq!(shot.tile, world.player().pos.offset(5, 0));
        assert_eq!(shot.hits, 1);
        for _ in 0..6 {
            f.tick(0.05);
        }
        assert_eq!(
            f.figure(id, &world, Pose::Idle).unwrap().tile,
            world.actor(id).pos
        );
        let mut world = combat_arena("heavy", 7).unwrap();
        let (id, events) = attack(&mut world, 1, Blow::Heavy);
        f.start(&world, &events);
        assert!(f.falling_at(world.actor(id).pos));
        assert_eq!(f.figure(id, &world, Pose::Idle).unwrap().pose, Pose::Idle);
        for _ in 0..8 {
            f.tick(0.05);
        }
        assert_eq!(f.figure(id, &world, Pose::Idle).unwrap().pose, Pose::Fallen);
        for _ in 0..4 {
            f.tick(0.05);
        }
        assert!(f.figure(id, &world, Pose::Idle).is_none());
        assert!(!f.falling_at(world.actor(id).pos));
    }

    #[test]
    fn an_unseen_attacker_gives_away_no_direction() {
        let mut world = combat_arena("wound", 7).unwrap();
        let mut events = world.perform(Action::Wait);
        for e in &mut events {
            if let Event::Strike(s) = e {
                s.attacker.visible = false;
            }
        }
        let mut f = Feedback::default();
        f.start(&world, &events);
        let s = f.current().unwrap();
        assert_eq!(direction(s), Vector2::ZERO);
        assert!(f.pending(s.attacker.id).is_none());
        for e in &mut events {
            if let Event::Strike(s) = e {
                s.defender.visible = false;
            }
        }
        f.start(&world, &events);
        assert!(f.current().is_none());
    }
}
