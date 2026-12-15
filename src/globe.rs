//! Orthographic projection with north up and a slightly elevated camera.
use crate::{frame::Cell, sky::Direction, terrain};
use std::f64::consts::TAU;
use std::time::Duration;

const TURN_SECONDS: f64 = 90.0;
const TILT: f64 = 12_f64.to_radians();
pub const CELL_ASPECT: f64 = 2.0;

pub fn camera(elapsed: Duration) -> f64 {
    // Look west over time to let the surface turn eastward under the camera.
    17_f64.to_radians() - TAU * (elapsed.as_secs_f64() % TURN_SECONDS / TURN_SECONDS)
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

#[derive(Clone, Copy)]
pub struct Disc {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

impl Disc {
    pub fn earth(width: usize, height: usize) -> Self {
        let span = (width as f64 / CELL_ASPECT).min(height as f64);
        Self {
            x: width as f64 * 0.5,
            y: height as f64 * 0.5,
            radius: (span / 2.0 - 1.0).max(span * 0.4),
        }
    }

    // Project one cell at a time. Retaining the normals and coordinates
    // between frames would cost 48 bytes for every point on the globe.
    pub fn normal(&self, col: usize, row: usize) -> Option<Vector> {
        let y = (self.y - row as f64 - 0.5) / self.radius;
        let x = (col as f64 + 0.5 - self.x) / (self.radius * CELL_ASPECT);
        let depth = 1.0 - x * x - y * y;
        if depth < 0.0 {
            return None;
        }
        Some(Vector {
            x,
            y,
            z: depth.sqrt(),
        })
    }
}

impl Vector {
    fn geographic(self, camera: f64) -> Direction {
        let (s, c) = TILT.sin_cos();
        Direction {
            longitude: camera + self.x.atan2(self.z * c - self.y * s),
            latitude: (self.y * c + self.z * s).clamp(-1.0, 1.0).asin(),
        }
    }

    pub fn surface(self, camera: f64, sun: Vector, unicode: bool) -> Cell {
        let position = self.geographic(camera);
        let (glyph, rgb) = terrain::sample(
            position.longitude,
            position.latitude,
            self.dot(sun),
            unicode,
        );
        Cell::new(glyph, rgb)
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
        assert_eq!(camera(Duration::ZERO), camera(Duration::from_secs(90)));
    }

    #[test]
    fn inverse_projection_round_trips_at_two_terminal_sizes() {
        for (width, height) in [(80, 24), (120, 40)] {
            let globe = Disc::earth(width, height);
            for y in 0..height {
                for x in 0..width {
                    if let Some(normal) = globe.normal(x, y) {
                        let projected = Vector::project(normal.geographic(0.0), 0.0);
                        assert!((projected.dot(normal) - 1.0).abs() < 1e-10);
                    }
                }
            }
        }
    }
}
