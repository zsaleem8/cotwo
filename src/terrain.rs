//! Offline, half-degree equirectangular map. See assets/README.md.

use std::f64::consts::{PI, TAU};

const WIDTH: usize = 720;
const HEIGHT: usize = 360;
const MAP: &[u8] = include_bytes!("../assets/earth.bin");

// A row index followed by runs packed as (last column << 3) | surface.
// Binary search only this latitude, without decompressing the atlas.
fn row_runs(y: usize) -> &'static [[u8; 2]] {
    let (words, _) = MAP.as_chunks::<2>();
    let offset = |i: usize| HEIGHT + 1 + usize::from(u16::from_le_bytes(words[i]));
    &words[offset(y)..offset(y + 1)]
}

fn surface_at(x: usize, y: usize) -> usize {
    let runs = row_runs(y);
    let i = runs.partition_point(|&word| usize::from(u16::from_le_bytes(word) >> 3) < x);
    usize::from(runs[i][0] & 7)
}

type Rgb = [u8; 3];

struct Surface {
    night: Rgb,
    day: Rgb,
    ascii: [char; 4],
    utf8: [char; 4],
}

// The order matches the biome indices emitted by tools/terrain.py. Even the
// dimmest land glyph is denser than the water on the illuminated hemisphere.
const SURFACES: [Surface; 5] = [
    Surface {
        night: [39, 76, 143],
        day: [98, 194, 255],
        ascii: ['.', '.', ':', ':'],
        utf8: ['·', '·', '░', '░'],
    },
    Surface {
        night: [107, 103, 50],
        day: [218, 225, 128],
        ascii: ['+', '*', '%', '#'],
        utf8: ['▒', '▒', '▓', '▓'],
    },
    Surface {
        night: [141, 83, 46],
        day: [255, 217, 145],
        ascii: ['=', '+', '*', '%'],
        utf8: ['▒', '▒', '▒', '▓'],
    },
    Surface {
        night: [29, 101, 67],
        day: [115, 230, 124],
        ascii: ['*', '%', '#', '@'],
        utf8: ['▒', '▓', '▓', '█'],
    },
    Surface {
        night: [110, 149, 190],
        day: [247, 253, 255],
        ascii: ['%', '#', '@', '@'],
        utf8: ['▓', '▓', '█', '█'],
    },
];

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| (f64::from(a[i]) * (1.0 - t) + f64::from(b[i]) * t).round() as u8)
}

// Blend adjoining biomes over a few degrees. At sea, nearby land instead
// increases the turquoise tint. The center cell always decides the glyph.
fn surface_color(x: usize, y: usize, biome: usize, light: f64) -> Rgb {
    let mut counts = [0_u8; SURFACES.len()];
    for dy in [-4, 0, 4] {
        let row = y.saturating_add_signed(dy).min(HEIGHT - 1);
        for dx in [WIDTH - 4, 0, 4] {
            let col = (x + dx) % WIDTH;
            counts[surface_at(col, row)] += 1;
        }
    }
    let surface = &SURFACES[biome];
    let base = mix(surface.night, surface.day, light);
    if counts[biome] == 9 {
        return base;
    }
    if biome == 0 {
        let shallow = mix([37, 105, 143], [97, 232, 214], light);
        return mix(base, shallow, (f64::from(9 - counts[0]) / 5.0).min(1.0));
    }
    let mut color = base;
    for (other, count) in counts.into_iter().enumerate().skip(1) {
        if other != biome && count > 0 {
            let neighbor = &SURFACES[other];
            let tint = mix(neighbor.night, neighbor.day, light);
            color = mix(color, tint, f64::from(count) / 10.0);
        }
    }
    color
}

/// Sample east longitude and north latitude in radians. Sunlight is the
/// signed dot product of the outward surface normal and the Sun direction.
pub fn sample(longitude: f64, latitude: f64, sunlight: f64, unicode: bool) -> (char, Rgb) {
    let lon = (longitude + PI).rem_euclid(TAU);
    let x = ((lon / TAU * WIDTH as f64) as usize) % WIDTH;
    let y = ((0.5 - latitude / PI) * HEIGHT as f64) as usize;
    let y = y.min(HEIGHT - 1);
    let biome = surface_at(x, y);
    let surface = &SURFACES[biome];

    // Gentle, geographically anchored variation avoids flicker while rotating.
    // Low ambient light keeps the continents readable on the night side.
    let texture =
        0.06 * (lon * 17.0 + latitude * 23.0).sin() + 0.04 * (lon * 31.0 - latitude * 13.0).cos();
    let intensity = if sunlight > 0.0 { 0.76 } else { 0.2 };
    let light = (0.24 + intensity * sunlight + texture).clamp(0.0, 1.0);
    let shades = if unicode { surface.utf8 } else { surface.ascii };
    let glyph = shades[(light * 3.0).round() as usize];
    (glyph, surface_color(x, y, biome, light))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_tracks_major_landmarks() {
        for y in 0..HEIGHT {
            let runs = row_runs(y);
            let mut next = 0;
            for &word in runs {
                let last = usize::from(u16::from_le_bytes(word) >> 3);
                assert!(last >= next);
                assert!(usize::from(word[0] & 7) < SURFACES.len());
                next = last + 1;
            }
            assert_eq!(next, WIDTH);
        }
        for (east, north, expected) in [
            (-34, 1, 0),   // Atlantic
            (37, -1, 1),   // East Africa
            (17, 22, 2),   // Sahara
            (130, -25, 2), // Australian interior
            (21, 0, 3),    // Congo Basin
            (-66, -4, 3),  // Amazon
            (0, -80, 4),   // Antarctica
        ] {
            let x = ((180 + east) * 2) as usize;
            let y = ((90 - north) * 2) as usize;
            assert_eq!(surface_at(x, y), expected, "{east}, {north}");
        }
    }

    #[test]
    fn projection_wraps_across_the_dateline_and_handles_the_poles() {
        for latitude in [-PI / 2.0, -0.7, 0.0, 0.4, PI / 2.0] {
            for longitude in [-PI, 0.314, 1.23] {
                let expected = sample(longitude, latitude, 0.3, false);
                for turns in [-9, -1, 1, 12] {
                    assert_eq!(
                        sample(longitude + f64::from(turns) * TAU, latitude, 0.3, false),
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn all_surfaces_brighten_without_losing_land_water_contrast() {
        let water = &SURFACES[0];
        for surface in &SURFACES[1..] {
            assert!(surface.ascii.iter().all(|g| !water.ascii.contains(g)));
            assert!(surface.utf8.iter().all(|g| !water.utf8.contains(g)));
        }
        for surface in &SURFACES {
            assert!(surface.ascii.iter().all(char::is_ascii_graphic));
            assert!(surface.utf8.iter().all(|g| !g.is_ascii()));
            assert!((0..3).all(|i| surface.day[i] > surface.night[i]));
        }
        for east in -180..180 {
            let lon = f64::from(east).to_radians();
            let (_, night) = sample(lon, 0.0, -1.0, false);
            let (_, day) = sample(lon, 0.0, 1.0, false);
            assert!(day[1] > night[1]);
            assert_eq!(day, sample(lon, 0.0, 1.0, true).1);
        }
    }

    #[test]
    fn shelf_off_west_africa_is_more_turquoise_than_open_water() {
        let ocean = surface_color(292, 178, 0, 1.0);
        let shore = surface_color(324, 147, 0, 1.0);
        assert!(shore[1] > ocean[1] && shore[2] < ocean[2]);
    }
}
