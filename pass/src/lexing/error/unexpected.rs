//! A character that starts no token, or the end of input (201).

use crate::grammar;
use crate::lexing::ErrorChumsky;
use chumsky::error::RichPattern;
use errors::{Diagnostic, Message};
use ir::location::{Span, Spanned};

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
            span: crate::chumsky_span::span(*err.span()),
            expected: expected(err),
            found: found(err),
            end_of_input: err.found().is_none(),
        }
    }
}

impl Spanned for Unexpected {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for Unexpected {
    fn code(&self) -> i32 {
        201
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

/// the character found, or `EOI`
fn found(err: &ErrorChumsky<'_>) -> Message {
    err.found()
        .map_or(Message::text(grammar::EOI).important(), |found| {
            Message::quoted(found.to_string().escape_default()).important()
        })
}
