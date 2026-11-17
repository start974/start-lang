use crate::grammar;
use crate::lexing::ErrorChumsky;
use chumsky::error::{RichPattern, RichReason};
use errors::{Error, Message};
use ir::location::Span;
use ir::token;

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
    /// the command is skipped
    UnknownCommand,
}

impl Custom {
    const ALL: [Custom; 6] = [
        Custom::InvalidEscape,
        Custom::CommentNotClosed,
        Custom::NumberWithoutDigit,
        Custom::UnescapedCharacter,
        Custom::EmptyCharacter,
        Custom::UnknownCommand,
    ];

    pub(super) fn message(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "invalid escape character",
            Custom::CommentNotClosed => "comment not closed",
            Custom::NumberWithoutDigit => "number without digit",
            Custom::UnescapedCharacter => "unescaped character",
            Custom::EmptyCharacter => "empty character",
            Custom::UnknownCommand => "unknown command",
        }
    }

    fn recovery(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "the escape is replaced by '\u{FFFD}'",
            Custom::CommentNotClosed => "the comment ends at the end of the file",
            Custom::NumberWithoutDigit => "the number is read as 0",
            Custom::UnescapedCharacter => "the character is kept",
            Custom::EmptyCharacter => "the character is replaced by '\u{FFFD}'",
            Custom::UnknownCommand => "the command is skipped",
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
            Custom::UnknownCommand => {
                Message::text("write one of the commands: ").append(Message::intersperse(
                    token::Command::ALL.map(|command| Message::quoted(command).important()),
                    Message::text(", "),
                ))
            }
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

pub fn error_lexing(err: &ErrorChumsky<'_>) -> Error {
    let span = err.span();
    let error =
        Error::new(201, Message::text("Lexing error")).with_span(Span::new(span.start, span.end));
    match err.reason() {
        RichReason::Custom(msg) => {
            let custom = Custom::of(msg);
            error
                .with_text(Message::text(msg).with_text("."))
                .with_recovery(Message::text(custom.recovery()))
                .with_help(custom.help())
        }
        // the character is underlined: the text only says what is wrong
        RichReason::ExpectedFound { .. } => {
            let text = match err.found() {
                Some(_) => "unexpected character.",
                None => "unexpected end of input.",
            };
            error
                .with_text(Message::text(text))
                .with_expected_found(expected(err), found(err))
                .with_recovery(Message::text("the character is skipped"))
                .with_help(Message::text("remove or replace this character"))
        }
    }
}

/// the label of a whole token, in `lexing`
pub(super) const TOKEN: &str = "TOKEN";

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
