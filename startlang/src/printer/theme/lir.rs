//! The look of `lir` (`--debug codegen`).

use super::Style;
use ir::lir::printer::Ann;
use std::fmt;

// ============================================================================
// Theme
// ============================================================================

/// the look of each piece of `lir`; `Theme::default()` has no color
#[derive(Debug, Clone, Default)]
pub struct Theme {
    keyword: Style,
    symbol: Style,
    definition_variable: Style,
    expression_variable: Style,
    number: Style,
    decimal: Style,
    character: Style,
    boolean: Style,
    comment: Style,
}

impl Theme {
    /// with colors, for a terminal: molokai-like, as the tokens
    pub fn colored() -> Self {
        Self {
            keyword: Style::rgb(0xf9, 0x26, 0x72),
            symbol: Style::rgb(0xf9, 0x26, 0x72),
            definition_variable: Style::rgb(0xa6, 0xe2, 0x2e),
            expression_variable: Style::rgb(0xf8, 0xf8, 0xf2),
            number: Style::rgb(0xae, 0x81, 0xff),
            decimal: Style::rgb(0xd4, 0xb8, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            boolean: Style::rgb(0xae, 0x81, 0xff),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
        }
    }

    /// write `text` with the look of `ann`
    pub fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Ann::Keyword => self.keyword,
            Ann::Symbol => self.symbol,
            Ann::DefinitionVariable => self.definition_variable,
            Ann::ExpressionVariable => self.expression_variable,
            Ann::Number => self.number,
            Ann::Decimal => self.decimal,
            Ann::Character => self.character,
            Ann::Boolean => self.boolean,
            Ann::Comment => self.comment,
        };
        write!(out, "{}", style.paint(text))
    }
}
