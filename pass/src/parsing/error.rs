use crate::grammar;
use crate::parsing::ErrorChumsky;
use errors::{Error, Message};
use ir::token::TokenKind;

/// the token is underlined: the text only says what is wrong, the blocks give
/// what was expected and what was found
pub fn error_parsing(err: &ErrorChumsky<'_>) -> Error {
    // the end of input is a token too, shown as nothing found
    let found = err
        .found()
        .map(|token| &token.value)
        .filter(|kind| !matches!(kind, TokenKind::EndOfInput));
    let text = found.map_or("unexpected end of input.", |_| "unexpected token.");
    let span = err.span();
    Error::new(301, Message::text("Parsing error"))
        .with_span(crate::chumsky_span::span(*span))
        .with_text(Message::text(text))
        .with_expected(grammar::expected(err.expected()))
        .with_found(self::found(found))
        .with_recovery(Message::text("the command is skipped up to the next \".\""))
        .with_help(Message::text(
            "write one of the expected tokens here, or end the command before with \".\"",
        ))
}

/// the token found, as in the grammar: `IDENTIFIER "x"`, `":="`, `EOI`
fn found(found: Option<&TokenKind>) -> Message {
    let named = |name: &str, token: &TokenKind| {
        Message::text(name)
            .important()
            .with_text(" ")
            .append(Message::quoted(token).important())
    };
    match found {
        None | Some(TokenKind::EndOfInput) => Message::text(grammar::EOI).important(),
        Some(token @ TokenKind::Identifier(_)) => named("IDENTIFIER", token),
        Some(token @ TokenKind::Keyword(_)) => named("KEYWORD", token),
        Some(token @ TokenKind::Command(_)) => named("COMMAND", token),
        Some(token @ TokenKind::Number(_)) => named("NUMBER", token),
        Some(token @ TokenKind::Character(_)) => named("CHAR", token),
        Some(token @ TokenKind::Operator(_)) => Message::quoted(token).important(),
    }
}
