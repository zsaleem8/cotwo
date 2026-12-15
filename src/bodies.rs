//! Sun and Moon markers, enlarged for visibility. Both share the globe's
//! camera, with distances compressed to fit the starfield.
use crate::frame::Cell;
use crate::globe::{CELL_ASPECT, Vector};

#[derive(Clone, Copy)]
struct Disc {
    x: f64,
    y: f64,
    radius: f64,
}

impl Disc {
    fn project(size: (usize, usize), direction: Vector, radius: f64) -> Self {
        let half_width = size.0 as f64 / (2.0 * CELL_ASPECT);
        let half_height = size.1 as f64 / 2.0;
        // Keep the projected bearing. Near conjunction, let the marker pass
        // behind Earth instead of abruptly switching sides at the center.
        let scale = ((half_width - radius) / direction.x.abs().max(0.25))
            .min((half_height - radius) / direction.y.abs().max(0.25));
        Self {
            x: (half_width + direction.x * scale) * CELL_ASPECT,
            y: half_height - direction.y * scale,
            radius,
        }
    }

    fn normal(&self, col: usize, row: usize) -> Option<Vector> {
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

fn moon_light(toward_sun: (f64, f64), illumination: f64) -> Vector {
    // A sphere lit from a unit vector with depth z shows (1 + z)/2 of
    // its disc illuminated. Aim the bright limb at the Sun on screen.
    let angle = toward_sun.1.atan2(toward_sun.0);
    let z = 2.0 * illumination.clamp(0.0, 1.0) - 1.0;
    let radius = (1.0 - z * z).sqrt();
    Vector {
        x: radius * angle.cos(),
        y: radius * angle.sin(),
        z,
    }
}

#[derive(Clone, Copy)]
pub struct Bodies {
    solar: Disc,
    lunar: Disc,
    light: Vector,
}

impl Bodies {
    pub fn new(size: (usize, usize), sun: Vector, moon: Vector, illumination: f64) -> Option<Self> {
        let (width, height) = size;
        if width < 20 || height < 8 {
            return None;
        }
        let scale = (width as f64 / CELL_ASPECT).min(height as f64);
        let solar = Disc::project(size, sun, (scale * 0.115).clamp(1.3, 7.0));
        let lunar = Disc::project(size, moon, (scale * 0.092).clamp(1.1, 5.5));
        let light = moon_light(
            ((solar.x - lunar.x) / CELL_ASPECT, lunar.y - solar.y),
            illumination,
        );
        Some(Self {
            solar,
            lunar,
            light,
        })
    }

    pub fn sample(&self, x: usize, y: usize, unicode: bool) -> Option<Cell> {
        if let Some(normal) = self.lunar.normal(x, y) {
            let brightness = normal.dot(self.light);
            if brightness <= 0.0 {
                return Some(Cell::new(if unicode { '·' } else { '.' }, [86, 99, 121]));
            }
            let shades = if unicode {
                ['▒', '▓', '█']
            } else {
                ['+', '%', '@']
            };
            let gray = (162.0 + brightness * 83.0) as u8;
            return Some(Cell::new(
                shades[(brightness * 2.0).round() as usize],
                [gray, gray, gray + 10],
            ));
        }
        let n = self.solar.normal(x, y)?;
        let shades = if unicode {
            ['░', '▒', '▓', '█']
        } else {
            ['+', '*', '#', '@']
        };
        Some(Cell::new(
            shades[(n.z * 3.0).round() as usize],
            [255, (145.0 + n.z * 99.0) as u8, (45.0 + n.z * 127.0) as u8],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_preserve_lit_fraction_and_limb_direction() {
        let disc = Disc {
            x: 100.0,
            y: 50.0,
            radius: 50.0,
        };
        for fraction in [0.0, 0.15, 0.5, 0.8, 1.0] {
            let light = moon_light((-1.0, 0.0), fraction);
            let mut total = 0;
            let mut lit = 0;
            for row in 0..100 {
                for col in 0..200 {
                    if let Some(normal) = disc.normal(col, row) {
                        total += 1;
                        lit += i32::from(normal.dot(light) > 0.0);
                    }
                }
            }
            assert!((lit as f64 / total as f64 - fraction).abs() < 0.01);
            if fraction == 0.5 {
                assert!(disc.normal(50, 50).unwrap().dot(light) > 0.0);
                assert!(disc.normal(150, 50).unwrap().dot(light) < 0.0);
            }
        }
    }
}
