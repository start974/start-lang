//! The look of the tokens (`--debug lexing`).

use super::Style;
use ir::token::printer::Ann;
use std::fmt;

// ============================================================================
// Theme
// ============================================================================

/// the look of each piece of the tokens; `Theme::default()` has no color
#[derive(Debug, Clone, Default)]
pub struct Theme {
    kind: Style,
    identifier: Style,
    number: Style,
    character: Style,
    keyword: Style,
    symbol: Style,
    comment: Style,
    documentation: Style,
}

impl Theme {
    /// with colors, for a terminal: molokai-like
    pub fn colored() -> Self {
        Self {
            kind: Style::rgb(0x66, 0xd9, 0xef),
            identifier: Style::rgb(0xa6, 0xe2, 0x2e),
            number: Style::rgb(0xae, 0x81, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            keyword: Style::rgb(0xf9, 0x26, 0x72),
            symbol: Style::rgb(0xf9, 0x26, 0x72),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
            documentation: Style::rgb(0xfd, 0x97, 0x1f).italic(),
        }
    }

    /// write `text` with the look of `ann`
    pub fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Ann::Kind => self.kind,
            Ann::Identifier => self.identifier,
            Ann::Number => self.number,
            Ann::Character => self.character,
            Ann::Keyword => self.keyword,
            Ann::Symbol => self.symbol,
            Ann::Comment => self.comment,
            Ann::Documentation => self.documentation,
        };
        write!(out, "{}", style.paint(text))
    }
}
