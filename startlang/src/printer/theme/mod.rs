//! The look on a terminal: a theme for the IRs (one for every IR: its pieces are
//! the same `Annotation`) and one for the errors, made of `Style`s.

use colored::{Color, ColoredString, Colorize as _};

pub mod error;
pub mod ir;

// ============================================================================
// Style
// ============================================================================

/// the look of a piece of text: its color, bold, italic
#[derive(Debug, Clone, Copy, Default)]
struct Style {
    color: Option<Color>,
    bold: bool,
    italic: bool,
}

impl Style {
    /// in `color`
    fn color(color: Color) -> Self {
        Self {
            color: Some(color),
            ..Self::default()
        }
    }

    /// in the color `#rrggbb`
    fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::color(Color::TrueColor { r, g, b })
    }

    fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    fn italic(self) -> Self {
        Self {
            italic: true,
            ..self
        }
    }

    /// `text` with this look
    fn paint(self, text: &str) -> ColoredString {
        let mut painted = text.normal();
        if let Some(color) = self.color {
            painted = painted.color(color);
        }
        if self.bold {
            painted = painted.bold();
        }
        if self.italic {
            painted = painted.italic();
        }
        painted
    }
}
