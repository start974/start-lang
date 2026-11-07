use crate::parser::ErrorChumsky;
use errors::{Error, Message};
use ir::location::Span;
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
    Error::new(202, Message::text("Parsing error"))
        .with_span(Span::new(span.start, span.end))
        .with_text(Message::text(text))
        .with_expected_found(
            expected(err),
            found.map_or(Message::text("end of input"), |token| {
                Message::quoted(token.to_string()).important()
            }),
        )
        .with_recovery(Message::text("the command is skipped up to the next \".\""))
        .with_help(Message::text(
            "write one of the expected tokens here, or end the command before with \".\"",
        ))
}

/// every token expected
fn expected(err: &ErrorChumsky<'_>) -> Message {
    let expected: Vec<_> = err
        .expected()
        .map(|expected| Message::quoted(expected.to_string()).important())
        .collect();
    Message::intersperse(expected, Message::text(", "))
}
