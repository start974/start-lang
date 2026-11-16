//! The look of the tokens (`--debug lexing`).

use super::Style;
use ir::token::printer::Ann;
use std::fmt;

/// the width of the tokens printed and the look of each piece;
/// `Theme::default()` has no color
#[derive(Debug, Clone)]
pub struct Theme {
    width: usize,
    kind: Style,
    identifier: Style,
    number: Style,
    character: Style,
    operator: Style,
    comment: Style,
    documentation: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            width: 80,
            kind: Style::default(),
            identifier: Style::default(),
            number: Style::default(),
            character: Style::default(),
            operator: Style::default(),
            comment: Style::default(),
            documentation: Style::default(),
        }
    }
}

impl Theme {
    /// with colors, for a terminal: molokai-like
    pub fn colored() -> Self {
        Self {
            width: 80,
            kind: Style::rgb(0x66, 0xd9, 0xef),
            identifier: Style::rgb(0xa6, 0xe2, 0x2e),
            number: Style::rgb(0xae, 0x81, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            operator: Style::rgb(0xf9, 0x26, 0x72),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
            documentation: Style::rgb(0xfd, 0x97, 0x1f).italic(),
        }
    }
}

impl ir::token::printer::Theme<Ann> for Theme {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Ann::Kind => self.kind,
            Ann::Identifier => self.identifier,
            Ann::Number => self.number,
            Ann::Character => self.character,
            Ann::Operator => self.operator,
            Ann::Comment => self.comment,
            Ann::Documentation => self.documentation,
        };
        write!(out, "{}", style.paint(text))
    }
}
