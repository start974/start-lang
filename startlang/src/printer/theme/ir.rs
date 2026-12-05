//! The look of the IRs (`--debug`, the TUI): one theme, for every `Annotation`.

use super::Style;
use ir::printer::{Annotation, Special};
use std::fmt;

// ============================================================================
// Theme
// ============================================================================

/// the look of each piece of an IR; `Theme::default()` has no color
#[derive(Debug, Clone, Default)]
pub struct Theme {
    keyword: Style,
    symbol: Style,
    definition_variable: Style,
    expression_variable: Style,
    type_variable: Style,
    type_builtin: Style,
    number: Style,
    decimal: Style,
    character: Style,
    boolean: Style,
    documentation: Style,
    comment: Style,
    error: Style,
    token_kind: Style,
    token_identifier: Style,
}

impl Theme {
    /// with colors, for a terminal: molokai-like
    pub fn colored() -> Self {
        Self {
            keyword: Style::rgb(0xf9, 0x26, 0x72),
            symbol: Style::rgb(0xf9, 0x26, 0x72),
            definition_variable: Style::rgb(0xa6, 0xe2, 0x2e),
            expression_variable: Style::rgb(0xf8, 0xf8, 0xf2),
            type_variable: Style::rgb(0x66, 0xd9, 0xef).italic(),
            type_builtin: Style::rgb(0x66, 0xd9, 0xef),
            number: Style::rgb(0xae, 0x81, 0xff),
            decimal: Style::rgb(0xd4, 0xb8, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            boolean: Style::rgb(0xae, 0x81, 0xff),
            documentation: Style::rgb(0xfd, 0x97, 0x1f).italic(),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
            error: Style::rgb(0xf9, 0x26, 0x72).bold(),
            token_kind: Style::rgb(0x66, 0xd9, 0xef),
            token_identifier: Style::rgb(0xa6, 0xe2, 0x2e),
        }
    }

    /// write `text` with the look of `ann`
    pub fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Annotation::Keyword => self.keyword,
            Annotation::Symbol => self.symbol,
            Annotation::DefinitionVariable => self.definition_variable,
            Annotation::ExpressionVariable => self.expression_variable,
            Annotation::TypeVariable => self.type_variable,
            Annotation::TypeBuiltin => self.type_builtin,
            Annotation::Number => self.number,
            Annotation::Decimal => self.decimal,
            Annotation::Character => self.character,
            Annotation::Boolean => self.boolean,
            Annotation::Documentation => self.documentation,
            Annotation::Comment => self.comment,
            Annotation::Special(Special::Error) => self.error,
            Annotation::Special(Special::TokenKind) => self.token_kind,
            Annotation::Special(Special::TokenIdentifier) => self.token_identifier,
        };
        write!(out, "{}", style.paint(text))
    }
}
