//! The cart uses the ordinary dialogue keys and replies. The wide picture
//! and both portraits belong to the ride, including a remembered lesson.
use crate::front::{rect, Page, FAINT, GOLD, INK, LIGHT, LINE, RAISED, SELECTED};
use crate::game::Game;
use dungeon_core::dialogue::{Dialogue, Portrait};
use godot::prelude::*;

pub const CLOSE: Rect2 = rect(1090., 10., 150., 32.);
pub const DISMISS: i32 = -2;
const ROAD: Rect2 = rect(40., 52., 1200., 360.);
const LEFT: f32 = 234.;
const WIDTH: f32 = 1280. - 2. * LEFT;

pub fn frame(time: f64) -> usize {
    (time * 6.) as usize % 6
}

pub fn row(n: usize) -> Rect2 {
    rect(LEFT, 548. + n as f32 * 33., WIDTH, 31.)
}

fn face(p: &mut Page, game: &Game, x: f32, name: &str, figure: Option<String>, colour: Color) {
    let area = rect(x, 444., 144., 144.);
    let border = area.grow(6.);
    p.portrait_ground(border, 67.);
    if let Some(look) = figure {
        game.art.portrait(&mut p.c, &look, area);
    } else if let Some(texture) = game.art.sheet("portraits/radnar") {
        p.c.draw_texture_rect(&texture, area, false);
    }
    p.outline(border, colour);
    for corner in [border.position, border.end()] {
        p.jewel(corner, 5., GOLD);
        p.jewel(corner, 3., SELECTED);
    }
    p.fit_center(rect(x - 25., 602., 194., 34.), name, 21, colour);
}

pub fn draw(p: &mut Page, game: &Game, d: &Dialogue, selected: usize) {
    let size = game.settings.font_size();
    let ink = if game.settings.contrast {
        Color::WHITE
    } else {
        INK
    };
    p.window(rect(10., 1., 1260., 718.));
    p.fit_center(rect(202., 5., 876., 40.), &d.place, 25, GOLD);
    p.rule(48., 25., 134.);
    p.button(
        CLOSE,
        dungeon_core::cart::leave_label(),
        14,
        CLOSE.contains_point(p.c.get_local_mouse_position()),
    );

    if let Some(cart) = game.art.sheet("heroic/cart") {
        let y = frame(game.anim_time) as f32 * 120.;
        p.c.draw_texture_rect_region(&cart, ROAD, rect(0., y, 400., 120.));
    }
    p.outline(ROAD.grow(1.), LINE);

    let passenger = match d.portrait {
        Portrait::Looter(bg) => Some(crate::figure::named(&game.world, &d.name, bg)),
        _ => None,
    };
    face(p, game, 58., &d.name, passenger, GOLD);
    face(
        p,
        game,
        1078.,
        &game.world.player().name,
        Some(crate::figure::of_player(&game.world)),
        LIGHT,
    );

    // Keep each reply's hit area fixed across all three text sizes.
    let mut font = size + 2;
    let height = loop {
        let h = p
            .body
            .get_multiline_string_size_ex(&d.line)
            .width(WIDTH)
            .font_size(font + 4)
            .done()
            .y
            .ceil();
        if h <= 119. || font <= 14 {
            break h;
        }
        font -= 1;
    };
    let top = 419. + ((119. - height) * 0.5).max(0.).round() + font as f32;
    p.paragraph(rect(LEFT, top, WIDTH, height + 2.), &d.line, font, ink);
    p.rule(LEFT, 540., WIDTH);
    for (i, reply) in d.replies.iter().enumerate() {
        let area = row(i);
        let hot = i == selected;
        p.c.draw_rect(area, if hot { SELECTED } else { RAISED });
        if hot {
            p.jewel(area.position + Vector2::new(0., 15.), 5., GOLD);
        }
        p.center(
            rect(LEFT + 4., area.position.y, 36., area.size.y),
            &(i + 1).to_string(),
            16,
            GOLD,
        );
        p.fit_left(
            rect(LEFT + 44., area.position.y + 4., WIDTH - 52., area.size.y),
            &reply.words,
            size,
            if hot { LIGHT } else { ink },
        );
    }
    p.fit_center(
        rect(50., 650., 1180., 30.),
        &game.name_keys(&d.detail),
        size.min(19),
        GOLD,
    );
    p.fit_center(
        rect(90., 681., 1100., 23.),
        dungeon_core::cart::controls(),
        14,
        FAINT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_cart_has_three_separate_replies_and_a_six_frame_ride() {
        assert_eq!(
            (0..7).map(|i| frame(i as f64 / 6.)).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4, 5, 0]
        );
        assert!(CLOSE.end().y < ROAD.position.y && ROAD.end().y < row(0).position.y);
        assert!(row(2).end().y < 650.);
        for n in 0..3 {
            assert_eq!(
                (0..3)
                    .filter(|&m| row(m).contains_point(row(n).center()))
                    .count(),
                1
            );
        }
    }
}
