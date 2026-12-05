//! A character that starts no token, or the end of input (201).

use super::TAG;
use crate::common::grammar;
use crate::lexing::ErrorChumsky;
use chumsky::error::RichPattern;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

// ============================================================================
// Unexpected
// ============================================================================

/// a character that starts no token (201), or the end of input
#[derive(Debug, Clone)]
pub struct Unexpected {
    span: Span,
    expected: Message,
    found: Message,
    end_of_input: bool,
}

impl Unexpected {
    /// `err`, an error of chumsky where no token starts
    pub(super) fn of(err: &ErrorChumsky<'_>) -> Self {
        Unexpected {
            span: crate::common::chumsky_span::span(*err.span()),
            expected: expected(err),
            found: found(err),
            end_of_input: err.found().is_none(),
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for Unexpected {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for Unexpected {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Unexpected character")
    }

    /// the character is underlined: the text only says what is wrong
    fn text(&self) -> Message {
        match self.end_of_input {
            false => Message::text("unexpected character."),
            true => Message::text("unexpected end of input."),
        }
    }

    fn expected(&self) -> Message {
        self.expected.clone()
    }

    fn found(&self) -> Message {
        self.found.clone()
    }

    fn recovery(&self) -> Message {
        Message::text("the character is skipped")
    }

    fn help(&self) -> Message {
        Message::text("remove or replace this character")
    }
}

// ============================================================================
// Expected and found
// ============================================================================

/// the label of a whole token, in `lexing`
pub(in crate::lexing) const TOKEN: &str = "TOKEN";

/// every token expected; before a character that starts no token, the
/// spaces and comments that could come first are no help: only `TOKEN`
fn expected(err: &ErrorChumsky<'_>) -> Message {
    let token = RichPattern::Label(TOKEN.into());
    if err.expected().any(|expected| *expected == token) {
        grammar::expected([&token])
    } else {
        grammar::expected(err.expected())
    }
}

/// the character found (a control character as `<LF> (new line)`, the names of
/// the grammar), or `EOI`
fn found(err: &ErrorChumsky<'_>) -> Message {
    err.found().map_or(Message::items([grammar::EOI]), |found| {
        Message::items([match *found {
            '\t' => "<HT> (horizontal tab)".to_string(),
            '\n' => "<LF> (new line)".to_string(),
            '\r' => "<CR> (carriage return)".to_string(),
            found => format!("\"{found}\""),
        }])
    })
}
