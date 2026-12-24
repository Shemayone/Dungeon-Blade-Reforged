//! How close the field is seen. Figures are drawn at two dots to every
//! dot of the ground, so the screen gives each of their dots the same
//! number of its own pixels only where a dot of the ground gets an even
//! number. The steps of the zoom are those, whatever the window is
//! scaled by.

/// The nearest and the farthest zoom, in the game's own 1280 by 720.
const NEAR: f32 = 4.0;
const FAR: f32 = 0.5;

/// How many screen pixels a dot of the ground may take where the window
/// is scaled by `stretch`. At one, the farthest, every second dot of a
/// figure is left out; from there on they are all shown, and even.
fn steps(stretch: f32) -> impl DoubleEndedIterator<Item = i32> {
    let fits = move |n: &i32| {
        let zoom = *n as f32 / stretch;
        (FAR - 0.01..=NEAR + 0.01).contains(&zoom)
    };
    // A small window may have no step within the range: two is always one.
    (1..=(NEAR * stretch).ceil().max(2.0) as i32)
        .filter(|n| *n == 1 || n % 2 == 0)
        .filter(move |n| *n == 2 || fits(n))
}

/// The step nearest to the zoom asked for. Between two as near, the one
/// that shows more of the field.
pub(crate) fn nearest(stretch: f32, zoom: f32) -> i32 {
    let want = zoom * stretch;
    let off = |n: i32| (n as f32 - want).abs();
    steps(stretch)
        .reduce(|best, n| if off(n) < off(best) - 0.01 { n } else { best })
        .unwrap_or(2)
}

/// The step after this one, closer or farther; the same at the end.
pub(crate) fn next(stretch: f32, now: i32, closer: bool) -> i32 {
    if closer {
        steps(stretch).find(|n| *n > now)
    } else {
        steps(stretch).rev().find(|n| *n < now)
    }
    .unwrap_or(now)
}

/// How far to slide the view, in screen pixels, so that it comes to rest
/// on whole ones: `centre` is the middle of the picture and `wish` the
/// slide asked for. Half a pixel off, dots would fall between two.
pub(crate) fn whole(centre: f32, wish: f32) -> f32 {
    centre - (centre - wish).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_shows_figures_with_even_dots() {
        // 1280x720, 1366x768, 1600x900, 1920x1080, 2560x1440, 3840x2160.
        for stretch in [1.0, 1.0667, 1.25, 1.5, 2.0, 3.0] {
            let all: Vec<i32> = steps(stretch).collect();
            assert!(all.len() >= 3, "{stretch}: {all:?}");
            assert!(all.iter().all(|n| *n == 1 || n % 2 == 0), "{all:?}");
            // The usual view never leaves a dot out.
            assert!(nearest(stretch, 2.0) >= 2, "{stretch}");
        }
        assert_eq!(steps(1.0).collect::<Vec<_>>(), [1, 2, 4]);
        assert_eq!(steps(1.5).collect::<Vec<_>>(), [1, 2, 4, 6]);
        assert_eq!(steps(0.3).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn the_usual_view_is_as_it_was_where_it_was_even() {
        assert_eq!(nearest(1.0, 2.0), 2);
        assert_eq!(nearest(2.0, 2.0), 4);
        assert_eq!(nearest(3.0, 2.0), 6);
    }

    #[test]
    fn the_keys_go_a_step_at_a_time_and_stop_at_the_ends() {
        assert_eq!(next(1.5, 2, true), 4);
        assert_eq!(next(1.5, 6, true), 6);
        assert_eq!(next(1.5, 2, false), 1);
        assert_eq!(next(1.5, 1, false), 1);
    }

    #[test]
    fn the_view_rests_on_whole_pixels() {
        for (centre, wish) in [(960.0, 0.0), (540.0, 232.5), (682.5, 0.0), (682.5, 34.1)] {
            let slide = whole(centre, wish);
            assert_eq!((centre - slide).fract(), 0.0);
            assert!((slide - wish).abs() <= 0.5);
        }
    }
}
