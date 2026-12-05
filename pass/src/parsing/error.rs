//! A token that does not fit the grammar, or the end of input (301).

use crate::common::grammar;
use crate::parsing::ErrorChumsky;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use ir::token::TokenKind;

// ============================================================================
// Error
// ============================================================================

/// an error of the parsing: a token that does not fit the grammar (301), or
/// the end of input
#[derive(Debug, Clone)]
pub struct Error {
    span: Span,
    expected: Message,
    found: Message,
    end_of_input: bool,
}

impl Error {
    /// `err`, an error of chumsky in the parsing
    pub(super) fn of(err: &ErrorChumsky<'_>) -> Self {
        // the end of input is a token too, shown as nothing found
        let found = err
            .found()
            .map(|token| &token.value)
            .filter(|kind| !matches!(kind, TokenKind::EndOfInput));
        Error {
            span: crate::common::chumsky_span::span(*err.span()),
            expected: grammar::expected(err.expected()),
            found: self::found(found),
            end_of_input: found.is_none(),
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for Error {
    fn span(&self) -> Span {
        self.span
    }
}

/// the tag of the errors of this pass
const TAG: &str = "PAR";

impl Diagnostic for Error {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Parsing error")
    }

    /// the token is underlined: the text only says what is wrong, the
    /// blocks give what was expected and what was found
    fn text(&self) -> Message {
        match self.end_of_input {
            false => Message::text("unexpected token."),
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
        match self.end_of_input {
            false => Message::text("the command is skipped up to the next command"),
            true => Message::text("the command is left out"),
        }
    }

    fn help(&self) -> Message {
        Message::text("write one of the expected tokens here, or start the next command")
    }
}

// ============================================================================
// Found
// ============================================================================

/// the token found, as in the grammar: `IDENTIFIER "x"`, `":="`, `"#eval"`, `EOI`
fn found(found: Option<&TokenKind>) -> Message {
    let named = |name: &str, token: &TokenKind| Message::items([format!("{name} \"{token}\"")]);
    match found {
        None | Some(TokenKind::EndOfInput) => Message::items([grammar::EOI]),
        Some(token @ TokenKind::Identifier(_)) => named("IDENTIFIER", token),
        Some(token @ TokenKind::Keyword(_)) => named("KEYWORD", token),
        Some(token @ TokenKind::Number(_)) => named("NUMBER", token),
        Some(token @ TokenKind::Decimal(_)) => named("FLOAT", token),
        Some(token @ TokenKind::Character(_)) => named("CHAR", token),
        Some(token @ (TokenKind::Symbol(_) | TokenKind::Query(_))) => {
            Message::items([format!("\"{token}\"")])
        }
    }
}
