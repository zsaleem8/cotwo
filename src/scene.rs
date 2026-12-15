use crate::frame::{self, Cell};
use crate::globe::{self, Globe, Vector};
use crate::sky::Sky;
use std::time::Duration;
use time::OffsetDateTime;

#[derive(Default)]
pub struct Scene {
    size: (usize, usize),
    stars: Vec<Cell>,
    cells: Vec<Cell>,
    globe: Globe,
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
    ) -> &[Cell] {
        let (width, height) = size;
        if size != self.size {
            self.stars = frame::starfield(width, height);
            self.globe = Globe::new(width, height);
            self.size = size;
        }
        let second = now.unix_timestamp();
        if self.snapshot.as_ref().is_none_or(|(t, _)| *t != second) {
            self.snapshot = Some((second, Sky::at(now)));
        }
        let sky = &self.snapshot.as_ref().unwrap().1;
        let camera = globe::camera(elapsed);
        let sun = Vector::project(sky.sun, camera);
        self.cells.clone_from(&self.stars);
        let moon = Vector::project(sky.moon, camera);
        crate::bodies::draw(&mut self.cells, size, sun, moon, sky.illumination, unicode);
        self.globe.draw(&mut self.cells, camera, sun, unicode);
        if clock {
            draw_clock(&mut self.cells, &self.stars, width, &sky.clock);
        }
        &self.cells
    }
}

fn draw_clock(cells: &mut [Cell], stars: &[Cell], width: usize, text: &str) {
    let height = cells.len() / width;
    if width < text.len() + 2 || height < 3 {
        return;
    }
    // Try the four corners, with one cell of padding on each side.
    for row in [height - 2, 1, height - 1, 0] {
        for col in [width - text.len() - 1, 1] {
            let start = row * width + col;
            let range = start - 1..start + text.len() + 1;
            if cells[range.clone()] == stars[range.clone()] {
                cells[range].fill(Cell::SPACE);
                for (cell, ch) in cells[start..].iter_mut().zip(text.chars()) {
                    *cell = Cell::new(ch, [232, 235, 244]);
                }
                return;
            }
        }
    }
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
                .to_vec()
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
                .to_vec();
            let utf = scene.render(size, Duration::ZERO, true, true, equinox());
            assert_eq!(utf.len(), size.0 * size.1);
            assert!(ascii.iter().zip(utf).all(|(a, b)| a.rgb == b.rgb));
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
        let mut center =
            |time| scene.render((81, 25), Duration::ZERO, false, false, time)[12 * 81 + 40];
        let noon = center(equinox());
        let midnight = center(equinox() + time::Duration::hours(12));
        assert!(noon.rgb[1] > midnight.rgb[1] + 50);
    }
}
