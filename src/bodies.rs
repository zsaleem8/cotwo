//! Sun and Moon markers, enlarged for visibility. Both share the globe's
//! camera, with distances compressed to fit the starfield.
use crate::frame::Cell;
use crate::globe::{CELL_ASPECT, Vector};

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

    fn paint(&self, cells: &mut [Cell], width: usize, shade: impl Fn(Vector) -> Cell) {
        let rx = self.radius * CELL_ASPECT;
        let bottom = ((self.y + self.radius).ceil() as usize).min(cells.len() / width);
        let right = ((self.x + rx).ceil() as usize).min(width);
        for row in (self.y - self.radius) as usize..bottom {
            let y = (self.y - row as f64 - 0.5) / self.radius;
            for col in (self.x - rx) as usize..right {
                let x = (col as f64 + 0.5 - self.x) / rx;
                let depth = 1.0 - x * x - y * y;
                if depth >= 0.0 {
                    cells[row * width + col] = shade(Vector {
                        x,
                        y,
                        z: depth.sqrt(),
                    });
                }
            }
        }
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

pub fn draw(
    cells: &mut [Cell],
    size: (usize, usize),
    sun: Vector,
    moon: Vector,
    illumination: f64,
    unicode: bool,
) {
    let (width, height) = size;
    if width < 20 || height < 8 {
        return;
    }
    let scale = (width as f64 / CELL_ASPECT).min(height as f64);
    let solar = Disc::project(size, sun, (scale * 0.115).clamp(1.3, 7.0));
    let lunar = Disc::project(size, moon, (scale * 0.092).clamp(1.1, 5.5));
    solar.paint(cells, width, |n| {
        let shades = if unicode {
            ['░', '▒', '▓', '█']
        } else {
            ['+', '*', '#', '@']
        };
        let glyph = shades[(n.z * 3.0).round() as usize];
        Cell::new(
            glyph,
            [255, (145.0 + n.z * 99.0) as u8, (45.0 + n.z * 127.0) as u8],
        )
    });
    let light = moon_light(
        ((solar.x - lunar.x) / CELL_ASPECT, lunar.y - solar.y),
        illumination,
    );
    lunar.paint(cells, width, |normal| {
        let brightness = normal.dot(light);
        if brightness <= 0.0 {
            Cell::new(if unicode { '·' } else { '.' }, [86, 99, 121])
        } else {
            let shades = if unicode {
                ['▒', '▓', '█']
            } else {
                ['+', '%', '@']
            };
            let gray = (162.0 + brightness * 83.0) as u8;
            Cell::new(
                shades[(brightness * 2.0).round() as usize],
                [gray, gray, gray + 10],
            )
        }
    });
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
        let mut cells = vec![Cell::SPACE; 200 * 100];
        for fraction in [0.0, 0.15, 0.5, 0.8, 1.0] {
            let light = moon_light((-1.0, 0.0), fraction);
            disc.paint(&mut cells, 200, |v| {
                Cell::new(if v.dot(light) > 0.0 { '#' } else { '.' }, [0; 3])
            });
            let lit = cells.iter().filter(|c| c.glyph == '#').count();
            let total = cells.iter().filter(|c| c.glyph != ' ').count();
            assert!((lit as f64 / total as f64 - fraction).abs() < 0.01);
            if fraction == 0.5 {
                assert_eq!(cells[50 * 200 + 50].glyph, '#');
                assert_eq!(cells[50 * 200 + 150].glyph, '.');
            }
        }
    }
}
