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

pub fn star(x: usize, y: usize) -> Cell {
    // Hash coordinates so stars stay put across frames and resizes.
    let mut seed = ((y << 16) | x) as u32;
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb352d);
    seed = (seed ^ (seed >> 15)).wrapping_mul(0x846ca68b);
    match seed >> 24 {
        1 => Cell::new('+', [186, 204, 229]),
        2..=5 => Cell::new('.', [113, 137, 168]),
        _ => Cell::SPACE,
    }
}

// Overwrite every cell, including blanks. Stream the escape sequences to
// the terminal's bounded writer rather than allocating a full ANSI frame.
pub fn encode(
    cells: impl Iterator<Item = Cell>,
    width: usize,
    color: bool,
    output: &mut impl Write,
) -> std::io::Result<()> {
    let mut previous = None;
    let mut row = 0;
    let mut remaining = 0;
    for Cell { glyph, rgb } in cells {
        if remaining == 0 {
            row += 1;
            write!(output, "\x1b[{row};1H")?;
            remaining = width;
        }
        remaining -= 1;
        if color && glyph != ' ' && previous != Some(rgb) {
            let [r, g, b] = rgb;
            write!(output, "\x1b[38;2;{r};{g};{b}m")?;
            previous = Some(rgb);
        }
        output.write_all(glyph.encode_utf8(&mut [0; 4]).as_bytes())?;
    }
    if previous.is_some() {
        output.write_all(b"\x1b[39m")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_repaint_blanks_and_batch_shared_colors() {
        let dot = Cell::new('.', [1, 2, 3]);
        let cells = [dot, Cell::SPACE, dot, dot];
        let mut output = Vec::new();
        encode(cells.into_iter(), 2, false, &mut output).unwrap();
        assert_eq!(output, b"\x1b[1;1H. \x1b[2;1H..");
        output.clear();
        encode(cells.into_iter(), 2, true, &mut output).unwrap();
        assert_eq!(output, b"\x1b[1;1H\x1b[38;2;1;2;3m. \x1b[2;1H..\x1b[39m");
    }
}
