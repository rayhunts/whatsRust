use qrcode::{Color, QrCode as Encoder};

/// The squares of a QR code, worked out once per code instead of once per frame.
pub struct QrModules {
    pub width: usize,
    is_dark: Vec<bool>,
}

impl QrModules {
    pub fn encode(text: &str) -> Option<Self> {
        let code = Encoder::new(text).ok()?;
        Some(Self {
            width: code.width(),
            is_dark: code
                .into_colors()
                .into_iter()
                .map(|color| color == Color::Dark)
                .collect(),
        })
    }

    /// Dark squares joined into horizontal strips: `(row, first column, length)`.
    /// This needs far fewer shapes, and leaves no hairline gaps between squares.
    pub fn dark_strips(&self) -> Vec<(usize, usize, usize)> {
        let mut strips = Vec::new();
        for (row, squares) in self.is_dark.chunks(self.width).enumerate() {
            let mut column = 0;
            for run in squares.chunk_by(|left, right| left == right) {
                if run[0] {
                    strips.push((row, column, run.len()));
                }
                column += run.len();
            }
        }
        strips
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_cover_exactly_the_dark_squares() {
        let modules = QrModules::encode("a code about as long as a real one, or so").unwrap();
        let mut covered = vec![false; modules.width * modules.width];
        for (row, column, length) in modules.dark_strips() {
            covered[row * modules.width + column..][..length].fill(true);
        }
        assert_eq!(covered, modules.is_dark);
        // Every QR code starts with the seven dark squares of its corner marker.
        assert_eq!(modules.dark_strips()[0], (0, 0, 7));
    }
}
