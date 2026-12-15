use crate::bodies::Bodies;
use crate::frame::{self, Cell};
use crate::globe::{self, Globe, Vector};
use crate::sky::Sky;
use std::time::Duration;
use time::OffsetDateTime;

#[derive(Default)]
pub struct Scene {
    snapshot: Option<(i64, Sky)>,
}

impl Scene {
    pub fn render(
        &mut self,
        size: (usize, usize),
        elapsed: Duration,
        clock: bool,
        unicode: bool,
        now: OffsetDateTime,
    ) -> impl Iterator<Item = Cell> {
        let (width, height) = size;
        let second = now.unix_timestamp();
        if self.snapshot.as_ref().is_none_or(|(t, _)| *t != second) {
            self.snapshot = Some((second, Sky::at(now)));
        }
        let sky = &self.snapshot.as_ref().unwrap().1;
        let camera = globe::camera(elapsed);
        let sun = Vector::project(sky.sun, camera);
        let moon = Vector::project(sky.moon, camera);
        let bodies = Bodies::new(size, sun, moon, sky.illumination);
        let globe = Globe::new(width, height);

        // Probe only the possible clock positions before emitting the frame.
        let foreground = move |x, y| {
            if let Some(normal) = globe.normal(x, y) {
                return Some(normal.surface(camera, sun, unicode));
            }
            bodies.as_ref()?.sample(x, y, unicode)
        };
        let text = sky.clock.as_bytes();
        let position = if clock {
            clock_position(size, text.len(), foreground)
        } else {
            None
        };
        (0..height).flat_map(move |y| {
            (0..width).map(move |x| {
                if let Some((left, row)) = position
                    && y == row
                    && (left..left + text.len() + 2).contains(&x)
                {
                    return match x - left {
                        0 => Cell::SPACE,
                        i if i > text.len() => Cell::SPACE,
                        i => Cell::new(text[i - 1] as char, [232, 235, 244]),
                    };
                }
                foreground(x, y).unwrap_or_else(|| frame::star(x, y))
            })
        })
    }
}

// Include one blank cell on each side of the clock.
fn clock_position(
    (width, height): (usize, usize),
    len: usize,
    foreground: impl Fn(usize, usize) -> Option<Cell>,
) -> Option<(usize, usize)> {
    if width < len + 2 || height < 3 {
        return None;
    }
    for row in [height - 2, 1, height - 1, 0] {
        for left in [width - len - 2, 0] {
            if (left..left + len + 2).all(|x| foreground(x, row).is_none()) {
                return Some((left, row));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equinox() -> OffsetDateTime {
        time::Date::from_calendar_date(2024, time::Month::March, 20)
            .unwrap()
            .with_hms(12, 0, 0)
            .unwrap()
            .assume_utc()
    }

    #[test]
    fn full_turn_repeats_a_fixed_sky_and_the_clock_erases_cleanly() {
        let mut scene = Scene::default();
        let mut render = |seconds, clock| {
            scene
                .render(
                    (80, 24),
                    Duration::from_secs(seconds),
                    clock,
                    false,
                    equinox(),
                )
                .collect::<Vec<_>>()
        };
        let africa = render(0, false);
        assert!(africa.iter().all(|cell| cell.glyph.is_ascii()));
        let americas = render(20, false);
        assert_ne!(africa, americas);
        assert_eq!(africa, render(72, false));
        let clock = render(72, true);
        let text: String = clock.iter().map(|cell| cell.glyph).collect();
        assert!(text.contains(&Sky::at(equinox()).clock));
        assert_eq!(africa, render(72, false));
    }

    #[test]
    fn switching_glyphs_keeps_all_terrain_colors_and_clock_positions() {
        let mut scene = Scene::default();
        for size in [(80, 24), (1, 1), (8, 4), (120, 40), (80, 24)] {
            let ascii = scene
                .render(size, Duration::ZERO, true, false, equinox())
                .collect::<Vec<_>>();
            let utf = scene
                .render(size, Duration::ZERO, true, true, equinox())
                .collect::<Vec<_>>();
            assert_eq!(utf.len(), size.0 * size.1);
            assert!(ascii.iter().zip(&utf).all(|(a, b)| a.rgb == b.rgb));
            if size.0 >= 80 {
                assert!(utf.iter().any(|c| !c.glyph.is_ascii()));
                assert_eq!(utf.iter().filter(|c| c.glyph.is_ascii_digit()).count(), 6);
            } else {
                assert!(!utf.iter().any(|c| c.glyph.is_ascii_digit()));
            }
        }
    }

    #[test]
    fn changing_wall_time_moves_the_terminator_without_turning_the_camera() {
        let mut scene = Scene::default();
        let mut center = |time| {
            scene
                .render((81, 25), Duration::ZERO, false, false, time)
                .nth(12 * 81 + 40)
                .unwrap()
        };
        let noon = center(equinox());
        let midnight = center(equinox() + time::Duration::hours(12));
        assert!(noon.rgb[1] > midnight.rgb[1] + 50);
    }
}
