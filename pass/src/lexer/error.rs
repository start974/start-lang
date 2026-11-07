use crate::lexer::ErrorChumsky;
use chumsky::error::RichReason;
use errors::{Error, Message};
use ir::location::Span;

/// the errors `lexing` reports itself (`Rich::custom`, which only carries
/// its message): each says how the lexer went on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Custom {
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    InvalidEscape,
    /// the comment ends at the end of the file
    CommentNotClosed,
    /// the number is read as 0
    NumberWithoutDigit,
    /// the character is kept
    UnescapedCharacter,
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    EmptyCharacter,
}

impl Custom {
    const ALL: [Custom; 5] = [
        Custom::InvalidEscape,
        Custom::CommentNotClosed,
        Custom::NumberWithoutDigit,
        Custom::UnescapedCharacter,
        Custom::EmptyCharacter,
    ];

    pub(super) fn message(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "invalid escape character",
            Custom::CommentNotClosed => "comment not closed",
            Custom::NumberWithoutDigit => "number without digit",
            Custom::UnescapedCharacter => "unescaped character",
            Custom::EmptyCharacter => "empty character",
        }
    }

    fn recovery(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "the escape is replaced by '\u{FFFD}'",
            Custom::CommentNotClosed => "the comment ends at the end of the file",
            Custom::NumberWithoutDigit => "the number is read as 0",
            Custom::UnescapedCharacter => "the character is kept",
            Custom::EmptyCharacter => "the character is replaced by '\u{FFFD}'",
        }
    }

    fn help(self) -> Message {
        match self {
            Custom::InvalidEscape => Message::text("write a valid escape"),
            Custom::CommentNotClosed => {
                Message::text("close it with ").append(Message::quoted("*)"))
            }
            Custom::NumberWithoutDigit => {
                Message::text("write at least one digit of its base after the prefix")
            }
            Custom::UnescapedCharacter => Message::text(r"write it as an escape: \', \n, \r or \t"),
            Custom::EmptyCharacter => Message::text("write a character between the quotes"),
        }
    }

    /// the error `message` was made from
    fn of(message: &str) -> Self {
        Custom::ALL
            .into_iter()
            .find(|custom| custom.message() == message)
            .expect("a custom error of `lexing`")
    }
}

pub fn error_lexing(err: &ErrorChumsky<'_>, offset: usize) -> Error {
    let (text, recovery, help) = match err.reason() {
        RichReason::Custom(msg) => {
            let custom = Custom::of(msg);
            (Message::text(msg.clone()), custom.recovery(), custom.help())
        }
        RichReason::ExpectedFound { .. } => (
            expected_found(err),
            "the character is skipped",
            Message::text("remove or replace this character"),
        ),
    };
    let span = err.span();
    Error::new(201, Message::text("Lexing error"))
        .with_span(Span::new(span.start, span.end).with_offset(offset))
        .with_text(text.with_text("."))
        .with_recovery(Message::text(recovery))
        .with_help(help)
}

/// what was expected, and what was found instead
fn expected_found(err: &ErrorChumsky<'_>) -> Message {
    let mut expected = err.expected();
    let msg = match (expected.next(), expected.next()) {
        (Some(expected), None) => Message::text("Lexer expected ")
            .append(Message::quoted(expected.to_string()))
            .append_if(err.found().is_some(), || Message::text(", found ")),
        _ if err.found().is_none() => return Message::text("Lexer unexpected end of input"),
        _ => Message::text("Lexer unknown token "),
    };
    msg.append_opt(
        err.found()
            .map(|found| Message::quoted(found.to_string().escape_default()).important()),
    )
}
