//! What a fight shows beside its blows: the tiles a heavy move will come
//! down on, a creature left wide open, and the card of the marked target
//! with what has become of each part of it. All of it is asked of
//! `World` (`melee.rs`); nothing is decided here but where it is drawn.

use dungeon_core::melee::{Coming, PartState};
use dungeon_core::wound::Location;
use dungeon_core::{ActorId, GridPos, World};
use godot::classes::{CanvasItem, Font};
use godot::prelude::*;

use crate::feedback;
use crate::front;
use crate::paint::TILE;

const DANGER: Color = Color::from_rgba8(236, 74, 44, 255);
const OPEN: Color = Color::from_rgba8(133, 225, 255, 255);
const HURT: Color = Color::from_rgba8(220, 170, 70, 255);
const MAIMED: Color = Color::from_rgba8(200, 50, 40, 255);
const WHOLE: Color = Color::from_rgba8(110, 130, 120, 255);
const BACKING: Color = Color::from_rgba8(10, 10, 10, 216);
const EMPTY: Color = Color::from_rgba8(40, 10, 10, 220);

fn capital(s: &str) -> String {
    let mut s = s.to_string();
    if let Some(first) = s.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    s
}

fn faded(c: Color, a: f32) -> Color {
    Color::from_rgba(c.r, c.g, c.b, a)
}

/// The tiles heavy moves will come down on, pulsing until they do.
pub(crate) fn ground(c: &mut Gd<CanvasItem>, world: &World, coming: &[Coming], time: f64) {
    let beat = (0.5 + 0.5 * (time * 6.0).sin()) as f32;
    let mut marked: Vec<GridPos> = coming.iter().flat_map(|m| m.tiles.clone()).collect();
    // A stone that rolls is plain to see where it is.
    let stones = world.rolling_stones();
    let next = world.struck_next().into_iter();
    marked.extend(next.filter(|p| stones.iter().all(|(_, s)| s != p)));
    marked.sort_by_key(|p| (p.y, p.x));
    marked.dedup();
    for p in marked {
        let level = &world.levels[p.level];
        if p.level != world.player().pos.level
            || !world.is_visible(p)
            || !level.tile(p.x, p.y).is_walkable()
        {
            continue;
        }
        let at = Vector2::new(p.x as f32, p.y as f32) * TILE;
        let area = Rect2::new(at, Vector2::splat(TILE)).grow(-1.0);
        c.draw_rect(area, faded(DANGER, 0.14 + 0.14 * beat));
        c.draw_rect_ex(area, faded(DANGER, 0.55 + 0.4 * beat))
            .filled(false)
            .width(1.0)
            .done();
        // Hatched, so that it does not rest on the colour alone.
        for n in 1..4 {
            let along = TILE * n as f32 / 4.0;
            c.draw_line(
                at + Vector2::new(along, 1.0),
                at + Vector2::new(1.0, along),
                faded(DANGER, 0.45),
            );
            c.draw_line(
                at + Vector2::new(TILE - 1.0, along),
                at + Vector2::new(along, TILE - 1.0),
                faded(DANGER, 0.45),
            );
        }
    }
}

/// Over a creature: that it is winding up and with what, or that it is
/// wide open. True if there was something to say.
pub(crate) fn over(
    c: &mut Gd<CanvasItem>,
    font: Option<&Gd<Font>>,
    world: &World,
    coming: &[Coming],
    id: ActorId,
    at: Vector2,
    time: f64,
) -> bool {
    let bob = ((time * 9.0).sin() * 1.5) as f32;
    let middle = at + Vector2::splat(TILE * 0.5);
    if let Some(m) = coming.iter().find(|m| m.by == id) {
        let words = m.name.unwrap_or("!!");
        if let Some(font) = font {
            feedback::label(
                c,
                font,
                middle + Vector2::new(0.0, -20.0 + bob),
                words,
                DANGER,
                20,
            );
        }
        return true;
    }
    if world.is_open(id) {
        // Brackets drawn back from the figure: nothing covers it.
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = middle + Vector2::new(x, y) * (TILE * 0.5 + 1.0 + bob * 0.5);
            c.draw_line_ex(corner, corner - Vector2::new(x * 7.0, 0.0), OPEN)
                .width(2.0)
                .done();
            c.draw_line_ex(corner, corner - Vector2::new(0.0, y * 7.0), OPEN)
                .width(2.0)
                .done();
        }
        return true;
    }
    false
}

/// The marked target: its name, its Hits, a figure coloured by what has
/// been hurt and maimed, and what it is about to do.
pub(crate) fn target(
    page: &mut front::Page,
    world: &World,
    coming: &[Coming],
    id: ActorId,
    area: Rect2,
) {
    let Some(stats) = world.actor(id).kind.stats() else {
        return;
    };
    let at = area.position;
    page.c.draw_rect(area, BACKING);
    let name = capital(world.actor_name(id));
    let parts = world.creature_parts(id);
    let left = if parts.is_empty() { 10.0 } else { 40.0 };
    if !parts.is_empty() {
        figure(&mut page.c, &parts, at + Vector2::new(9.0, 14.0));
    }
    let wide = area.size.x - left - 8.0;
    let row = |y: f32| front::rect(at.x + left, at.y + y, wide, 18.0);
    page.fit_left(row(4.0), &name, 15, front::INK);
    let actor = world.actor(id);
    let all = stats.hits + actor.extra_hits + world.out_of_tier(id) as u32;
    let rest = all.saturating_sub(actor.hits_taken);
    let bar = front::rect(at.x + left, at.y + 25.0, wide, 5.0);
    page.c.draw_rect(bar, EMPTY);
    page.c.draw_rect(
        front::rect(
            bar.position.x,
            bar.position.y,
            wide * rest as f32 / all.max(1) as f32,
            5.0,
        ),
        MAIMED,
    );
    let maimed: Vec<&str> = parts
        .iter()
        .filter(|(_, s)| *s == PartState::Maimed)
        .map(|(l, _)| l.name())
        .collect();
    let mut state = if maimed.is_empty() {
        format!("{rest} of {all} Hits left")
    } else {
        format!("{rest} of {all}, {} maimed", maimed.join(" and "))
    };
    if world.is_bleeding(id) {
        state += ", bleeding";
    }
    page.fit_left(row(34.0), &state, 13, front::FAINT);
    let (words, colour) = if let Some(m) = coming.iter().find(|m| m.by == id) {
        match (m.name, m.answer) {
            (Some(name), Some(answer)) => (capital(&format!("{name}: {answer}")), DANGER),
            _ => ("Something heavy is coming".to_string(), DANGER),
        }
    } else if world.is_open(id) {
        ("Wide open: strike now".to_string(), OPEN)
    } else if let Some(at) = world.known_weak_part(id) {
        (format!("Weak at the {}", at.name()), front::GOLD)
    } else {
        return;
    };
    page.fit_left(row(53.0), &words, 13, colour);
}

fn figure(c: &mut Gd<CanvasItem>, parts: &[(Location, PartState)], at: Vector2) {
    let colour = |place: Location| match parts.iter().find(|(l, _)| *l == place) {
        Some((_, PartState::Maimed)) => MAIMED,
        Some((_, PartState::Hurt)) => HURT,
        _ => WHOLE,
    };
    let block = |c: &mut Gd<CanvasItem>, x: f32, y: f32, w: f32, h: f32, place| {
        c.draw_rect(front::rect(at.x + x, at.y + y, w, h), colour(place));
    };
    if parts.iter().any(|(l, _)| *l == Location::Arms) {
        c.draw_circle(at + Vector2::new(11.0, 5.0), 5.0, colour(Location::Head));
        block(c, 6.0, 11.0, 10.0, 14.0, Location::Body);
        block(c, 1.0, 11.0, 4.0, 15.0, Location::Arms);
        block(c, 17.0, 11.0, 4.0, 15.0, Location::Arms);
        block(c, 6.0, 26.0, 4.0, 13.0, Location::Legs);
        block(c, 12.0, 26.0, 4.0, 13.0, Location::Legs);
    } else {
        // On four legs or more, head to the left.
        c.draw_circle(at + Vector2::new(4.0, 13.0), 4.5, colour(Location::Head));
        block(c, 8.0, 12.0, 15.0, 10.0, Location::Body);
        for x in [8.0, 13.0, 19.0] {
            block(c, x, 23.0, 3.0, 10.0, Location::Legs);
        }
    }
}
