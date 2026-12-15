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
