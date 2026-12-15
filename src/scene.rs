use crate::bodies::Bodies;
use crate::frame::{self, Cell};
use crate::globe::{self, Disc, Vector};
use crate::playback::Playback;
use crate::sky::{Sky, local_clock};
use std::fmt::Write;
use time::OffsetDateTime;

#[derive(Default)]
pub struct Scene {
    snapshot: Option<(i64, Sky)>,
    clock: Option<(i64, String)>,
    speed_line: String,
}

impl Scene {
    pub fn render(
        &mut self,
        size: (usize, usize),
        playback: &Playback,
        unicode: bool,
        now: OffsetDateTime,
    ) -> impl Iterator<Item = Cell> {
        let (width, height) = size;
        let second = now.unix_timestamp();
        // Keep the entire astronomical snapshot still while paused.
        // On resume the same camera projects Earth and the current UTC sky.
        if self
            .snapshot
            .as_ref()
            .is_none_or(|(t, _)| !playback.paused && *t != second)
        {
            self.snapshot = Some((second, Sky::at(now)));
        }
        let sky = &self.snapshot.as_ref().unwrap().1;
        let camera = globe::camera(playback.earth_time());
        let sun = Vector::project(sky.sun, camera);
        let moon = Vector::project(sky.moon, camera);
        let bodies = Bodies::new(size, sun, moon, sky.illumination);
        let globe = Disc::earth(width, height);

        // Probe only the possible clock positions before emitting the frame.
        let foreground = move |x, y| {
            if let Some(normal) = globe.normal(x, y) {
                return Some(normal.surface(camera, sun, unicode));
            }
            bodies.as_ref()?.sample(x, y, unicode)
        };
        let info = if playback.show_info {
            if self.clock.as_ref().is_none_or(|(t, _)| *t != second) {
                self.clock = Some((second, local_clock(now)));
            }
            let clock = &self.clock.as_ref().unwrap().1;
            self.speed_line.clear();
            if playback.paused {
                self.speed_line.push_str("Paused ");
            }
            write!(self.speed_line, "{:.2}x", playback.speed()).unwrap();
            Info::place(size, [clock, &self.speed_line], foreground)
        } else {
            None
        };
        (0..height).flat_map(move |y| {
            (0..width).map(move |x| {
                info.and_then(|panel| panel.cell(x, y))
                    .or_else(|| foreground(x, y))
                    .unwrap_or_else(|| frame::star(x, y))
            })
        })
    }
}

#[derive(Clone, Copy)]
struct Info<'a> {
    lines: [&'a str; 2],
    left: usize,
    top: usize,
    width: usize,
}

impl<'a> Info<'a> {
    fn place(
        (width, height): (usize, usize),
        lines: [&'a str; 2],
        foreground: impl Fn(usize, usize) -> Option<Cell>,
    ) -> Option<Self> {
        // Both lines are ASCII. Leave a blank column on each side.
        let span = lines[0].len().max(lines[1].len()) + 2;
        if width < span || height < 3 {
            return None;
        }
        for top in [height - 3, 1, height - 2, 0] {
            for left in [width - span, 0] {
                if (top..top + 2).all(|y| (left..left + span).all(|x| foreground(x, y).is_none())) {
                    return Some(Self {
                        lines,
                        left,
                        top,
                        width: span,
                    });
                }
            }
        }
        None
    }

    fn cell(self, x: usize, y: usize) -> Option<Cell> {
        if !(self.left..self.left + self.width).contains(&x) {
            return None;
        }
        let line = self.lines.get(y.checked_sub(self.top)?)?;
        let start = self.left + self.width - 1 - line.len();
        let glyph = x.checked_sub(start).and_then(|i| line.as_bytes().get(i));
        Some(match glyph {
            Some(&ch) => Cell::new(ch as char, [232, 235, 244]),
            None => Cell::SPACE,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn equinox() -> OffsetDateTime {
        time::Date::from_calendar_date(2024, time::Month::March, 20)
            .unwrap()
            .with_hms(12, 0, 0)
            .unwrap()
            .assume_utc()
    }

    #[test]
    fn full_turn_repeats_a_fixed_sky_and_info_erases_cleanly() {
        let mut scene = Scene::default();
        let mut render = |seconds, show_info| {
            let mut playback = Playback::default();
            playback.show_info = show_info;
            playback.advance_to(Duration::from_secs(seconds));
            scene
                .render((80, 24), &playback, false, equinox())
                .collect::<Vec<_>>()
        };
        let africa = render(0, false);
        assert!(africa.iter().all(|cell| cell.glyph.is_ascii()));
        let americas = render(25, false);
        assert_ne!(africa, americas);
        assert_eq!(africa, render(90, false));
        let clock = render(90, true);
        let text: String = clock.iter().map(|cell| cell.glyph).collect();
        assert!(text.contains(&local_clock(equinox())));
        assert!(text.contains("1.00x"));
        assert_eq!(africa, render(90, false));
    }

    #[test]
    fn switching_glyphs_keeps_all_terrain_colors_and_clock_positions() {
        let mut scene = Scene::default();
        let playback = Playback::default();
        for size in [(80, 24), (1, 1), (8, 4), (120, 40), (80, 24)] {
            let ascii = scene
                .render(size, &playback, false, equinox())
                .collect::<Vec<_>>();
            let utf = scene
                .render(size, &playback, true, equinox())
                .collect::<Vec<_>>();
            assert_eq!(utf.len(), size.0 * size.1);
            assert!(ascii.iter().zip(&utf).all(|(a, b)| a.rgb == b.rgb));
            if size.0 >= 80 {
                assert!(utf.iter().any(|c| !c.glyph.is_ascii()));
                assert_eq!(utf.iter().filter(|c| c.glyph.is_ascii_digit()).count(), 9);
            } else {
                assert!(!utf.iter().any(|c| c.glyph.is_ascii_digit()));
            }
        }
    }

    #[test]
    fn pause_freezes_the_whole_scene_and_resume_uses_current_utc() {
        let mut playback = Playback::default();
        playback.show_info = false;
        playback.advance_to(Duration::from_secs(10));
        let mut scene = Scene::default();
        let render = |scene: &mut Scene, playback: &Playback, time| {
            scene
                .render((120, 40), playback, true, time)
                .collect::<Vec<_>>()
        };
        let before = render(&mut scene, &playback, equinox());
        playback.paused = true;
        playback.faster();
        playback.advance_to(Duration::from_secs(130));
        let later = equinox() + time::Duration::hours(12);
        assert_eq!(before, render(&mut scene, &playback, later));

        playback.show_info = true;
        let text: String = render(&mut scene, &playback, later)
            .iter()
            .map(|c| c.glyph)
            .collect();
        assert!(text.contains(&local_clock(later)));
        assert!(text.contains("Paused 1.25x"));
        playback.show_info = false;
        playback.paused = false;
        let resumed = render(&mut scene, &playback, later);
        assert_ne!(before, resumed);
        assert_eq!(resumed, render(&mut Scene::default(), &playback, later));
    }

    #[test]
    fn changing_wall_time_moves_the_terminator_without_turning_the_camera() {
        let mut scene = Scene::default();
        let playback = Playback::default();
        let mut center = |time| {
            scene
                .render((81, 25), &playback, false, time)
                .nth(12 * 81 + 40)
                .unwrap()
        };
        let noon = center(equinox());
        let midnight = center(equinox() + time::Duration::hours(12));
        assert!(noon.rgb[1] > midnight.rgb[1] + 50);
    }
}
