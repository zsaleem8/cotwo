//! Orthographic projection with north up and a slightly elevated camera.
use crate::{frame::Cell, sky::Direction, terrain};
use std::f64::consts::TAU;
use std::time::Duration;

const TILT: f64 = 12_f64.to_radians();
pub const CELL_ASPECT: f64 = 2.0;

pub fn camera(elapsed: Duration) -> f64 {
    // Look west over time to let the surface turn eastward under the camera.
    17_f64.to_radians() - TAU * (elapsed.as_secs_f64() % 72.0 / 72.0)
}

#[derive(Clone, Copy, Debug)]
pub struct Vector {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector {
    pub fn project(direction: Direction, camera: f64) -> Self {
        let (east, forward) = (direction.longitude - camera).sin_cos();
        let (north, radius) = direction.latitude.sin_cos();
        let (s, c) = TILT.sin_cos();
        Self {
            x: east * radius,
            y: north * c - forward * radius * s,
            z: north * s + forward * radius * c,
        }
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

struct Point {
    index: usize,
    normal: Vector,
    offset: f64,
    latitude: f64,
}

#[derive(Default)]
pub struct Globe {
    points: Vec<Point>,
}

impl Globe {
    pub fn new(width: usize, height: usize) -> Self {
        let span = (width as f64 / CELL_ASPECT).min(height as f64);
        let radius = (span / 2.0 - 1.0).max(span * 0.4);
        let mut points = Vec::new();
        let (s, c) = TILT.sin_cos();
        for row in 0..height {
            let y = (height as f64 * 0.5 - row as f64 - 0.5) / radius;
            for col in 0..width {
                let x = (col as f64 + 0.5 - width as f64 * 0.5) / (radius * CELL_ASPECT);
                let depth = 1.0 - x * x - y * y;
                if depth < 0.0 {
                    continue;
                }
                let z = depth.sqrt();
                // Undo the camera tilt once per resize. Only the longitude
                // changes on the next frame, so no per-frame inverse trig.
                points.push(Point {
                    index: row * width + col,
                    normal: Vector { x, y, z },
                    offset: x.atan2(z * c - y * s),
                    latitude: (y * c + z * s).clamp(-1.0, 1.0).asin(),
                });
            }
        }
        Self { points }
    }

    pub fn draw(&self, cells: &mut [Cell], camera: f64, sun: Vector, unicode: bool) {
        for point in &self.points {
            let (glyph, rgb) = terrain::sample(
                camera + point.offset,
                point.latitude,
                point.normal.dot(sun),
                unicode,
            );
            cells[point.index] = Cell::new(glyph, rgb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_wraps_and_keeps_light_attached_to_geography() {
        let sun = Direction {
            longitude: 1.2,
            latitude: -0.1,
        };
        let location = Direction {
            longitude: 0.5,
            latitude: 0.2,
        };
        let light = |t| {
            let angle = camera(Duration::from_secs(t));
            Vector::project(location, angle).dot(Vector::project(sun, angle))
        };
        assert!((light(0) - light(27)).abs() < 1e-12);
        assert_eq!(camera(Duration::ZERO), camera(Duration::from_secs(72)));
    }

    #[test]
    fn inverse_projection_round_trips_at_two_terminal_sizes() {
        for (width, height) in [(80, 24), (120, 40)] {
            let globe = Globe::new(width, height);
            for p in globe.points {
                let direction = Direction {
                    longitude: p.offset,
                    latitude: p.latitude,
                };
                assert!((Vector::project(direction, 0.0).dot(p.normal) - 1.0).abs() < 1e-10);
            }
        }
    }
}
