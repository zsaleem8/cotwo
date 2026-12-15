use std::io::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub glyph: char,
    pub rgb: [u8; 3],
}

impl Cell {
    pub const SPACE: Self = Self::new(' ', [0; 3]);

    pub const fn new(glyph: char, rgb: [u8; 3]) -> Self {
        Self { glyph, rgb }
    }
}

pub fn starfield(width: usize, height: usize) -> Vec<Cell> {
    // Hash coordinates so stars stay put across frames and resizes.
    (0..width * height)
        .map(|i| {
            let x = i % width;
            let y = i / width;
            let mut seed = ((y << 16) | x) as u32;
            seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb352d);
            seed = (seed ^ (seed >> 15)).wrapping_mul(0x846ca68b);
            match seed >> 24 {
                1 => Cell::new('+', [186, 204, 229]),
                2..=5 => Cell::new('.', [113, 137, 168]),
                _ => Cell::SPACE,
            }
        })
        .collect()
}

// Position each row explicitly. Every cell is overwritten, even when a clock
// or a planet moves away. Writes into the in-memory buffer are infallible.
pub fn encode(cells: &[Cell], width: usize, color: bool, output: &mut Vec<u8>) {
    let mut previous = None;
    for (y, row) in cells.chunks_exact(width).enumerate() {
        write!(output, "\x1b[{};1H", y + 1).unwrap();
        for &Cell { glyph, rgb } in row {
            if color && glyph != ' ' && previous != Some(rgb) {
                let [r, g, b] = rgb;
                write!(output, "\x1b[38;2;{r};{g};{b}m").unwrap();
                previous = Some(rgb);
            }
            write!(output, "{glyph}").unwrap();
        }
    }
    if previous.is_some() {
        output.extend_from_slice(b"\x1b[39m");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_repaint_blanks_and_batch_shared_colors() {
        let dot = Cell::new('.', [1, 2, 3]);
        let cells = [dot, Cell::SPACE, dot, dot];
        let mut output = Vec::new();
        encode(&cells, 2, false, &mut output);
        assert_eq!(output, b"\x1b[1;1H. \x1b[2;1H..");
        output.clear();
        encode(&cells, 2, true, &mut output);
        assert_eq!(output, b"\x1b[1;1H\x1b[38;2;1;2;3m. \x1b[2;1H..\x1b[39m");
    }
}
