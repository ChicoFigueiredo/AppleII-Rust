//! Colour of a [`Dot::ink`](crate::document::Dot) on a colour profile (JX-80): the four primary
//! inks of the ribbon and how each colour index is mixed from them. The preview and the PDF both
//! use this module; overlapping inks mix subtractively (multiply), so yellow over cyan is green.
//!
//! The index is the parameter of ESC r (ESC/P Reference Manual, "Select printing color"). The RGB
//! values are approximations chosen by the project, not measured from an Epson ribbon.

/// One band of the colour ribbon, in printing order (yellow first, as the manual recommends).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primary {
    Yellow,
    Magenta,
    Cyan,
    Black,
}

impl Primary {
    pub const ALL: [Primary; 4] = [
        Primary::Yellow,
        Primary::Magenta,
        Primary::Cyan,
        Primary::Black,
    ];

    /// Approximate colour of the ink on white paper (sRGB).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Primary::Yellow => [255, 222, 30],
            Primary::Magenta => [215, 50, 140],
            Primary::Cyan => [70, 165, 220],
            Primary::Black => [20, 20, 32],
        }
    }
}

/// Highest colour index of ESC r.
pub const MAX_INK: u8 = 6;

/// Primary inks of colour index `ink`: 0 black, 1 magenta, 2 cyan, 3 violet, 4 yellow, 5 red,
/// 6 green. An index out of range (only a damaged document has one) prints black.
pub fn primaries(ink: u8) -> &'static [Primary] {
    use Primary::{Black, Cyan, Magenta, Yellow};
    match ink {
        1 => &[Magenta],
        2 => &[Cyan],
        3 => &[Magenta, Cyan],
        4 => &[Yellow],
        5 => &[Yellow, Magenta],
        6 => &[Yellow, Cyan],
        _ => &[Black],
    }
}
