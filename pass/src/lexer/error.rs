use crate::lexer::ErrorChumsky;
use chumsky::error::RichReason;
use errors::{Error, Message};
use ir::location::Span;

pub fn error_lexing(err: &ErrorChumsky<'_>, offset: usize) -> Error {
    let (text, recovery, help) = match err.reason() {
        // an invalid escape (`lexing::invalid_escape`): the literal is kept
        RichReason::Custom(msg) => (
            Message::text(msg.clone()),
            "the escape is replaced by '\u{FFFD}'",
            "write a valid escape",
        ),
        RichReason::ExpectedFound { .. } => (
            expected_found(err),
            "the character is skipped",
            "remove or replace this character",
        ),
    };
    let span = err.span();
    Error::new(201, Message::text("Lexing error"))
        .with_span(Span::new(span.start, span.end).with_offset(offset))
        .with_text(text.with_text("."))
        .with_recovery(Message::text(recovery))
        .with_help(Message::text(help))
}

/// what was expected, and what was found instead
fn expected_found(err: &ErrorChumsky<'_>) -> Message {
    let mut expected = err.expected();
    let msg = match (expected.next(), expected.next()) {
        (Some(expected), None) => Message::text("Lexer expected ")
            .append(Message::quoted(expected.to_string()))
            .append_if(err.found().is_some(), || Message::text(", found ")),
        _ => Message::text("Lexer unknow token "),
    };
    msg.append_opt(
        err.found()
            .map(|found| Message::quoted(found.to_string().escape_default()).important()),
    )
}
