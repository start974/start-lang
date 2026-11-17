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
    /// a number of `Base` without digit: the number is read as 0
    WithoutDigit(Base),
    /// the character is kept
    UnescapedCharacter,
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    EmptyCharacter,
    /// the command is skipped
    UnknownCommand,
}

/// the base of a number written with a prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Base {
    Hex,
    Oct,
    Bin,
}

impl Custom {
    const ALL: [Custom; 8] = [
        Custom::InvalidEscape,
        Custom::CommentNotClosed,
        Custom::WithoutDigit(Base::Hex),
        Custom::WithoutDigit(Base::Oct),
        Custom::WithoutDigit(Base::Bin),
        Custom::UnescapedCharacter,
        Custom::EmptyCharacter,
        Custom::UnknownCommand,
    ];

    pub(super) fn message(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "invalid escape character",
            Custom::CommentNotClosed => "comment not closed",
            Custom::WithoutDigit(Base::Hex) => "hexadecimal number without digit",
            Custom::WithoutDigit(Base::Oct) => "octal number without digit",
            Custom::WithoutDigit(Base::Bin) => "binary number without digit",
            Custom::UnescapedCharacter => "unescaped character",
            Custom::EmptyCharacter => "empty character",
            Custom::UnknownCommand => "unknown command",
        }
    }

    fn recovery(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "the escape is replaced by '\u{FFFD}'",
            Custom::CommentNotClosed => "the comment ends at the end of the file",
            Custom::WithoutDigit(_) => "the number is read as 0",
            Custom::UnescapedCharacter => "the character is kept",
            Custom::EmptyCharacter => "the character is replaced by '\u{FFFD}'",
            Custom::UnknownCommand => "the command is skipped",
        }
    }

    fn help(self) -> Message {
        match self {
            Custom::InvalidEscape => Message::text("write one of the escapes of the note"),
            Custom::CommentNotClosed => Message::text("close the comment"),
            Custom::WithoutDigit(_) => {
                Message::text("write at least one digit of its base after the prefix")
            }
            Custom::UnescapedCharacter => {
                Message::text("write it as one of the escapes of the note")
            }
            Custom::EmptyCharacter => Message::text("write a character between the quotes"),
            Custom::UnknownCommand => Message::text("write one of the commands of the note"),
        }
    }

    /// what was expected instead, for the note: in the names of the grammar,
    /// a fixed text in quotes; empty if nothing is said
    fn expected(self) -> Message {
        let items: &[&str] = match self {
            Custom::InvalidEscape => &[
                r#""\\""#,
                r#""\"""#,
                r#""\'""#,
                r#""\n""#,
                r#""\r""#,
                r#""\t""#,
                r#""\" DIGIT{3}"#,
                r#""\x" DIGIT_HEX{2}"#,
                r#""\o" DIGIT_OCT{3}"#,
                r#""\u{" DIGIT_HEX+ "}""#,
            ],
            Custom::CommentNotClosed => &[r#""*)""#],
            Custom::WithoutDigit(Base::Hex) => &[r#""0"…"9""#, r#""a"…"f""#, r#""A"…"F""#],
            Custom::WithoutDigit(Base::Oct) => &[r#""0"…"7""#],
            Custom::WithoutDigit(Base::Bin) => &[r#""0""#, r#""1""#],
            Custom::UnescapedCharacter => &[r#""\'""#, r#""\n""#, r#""\r""#, r#""\t""#],
            Custom::UnknownCommand => {
                return Message::intersperse(
                    token::Command::ALL.map(|command| Message::quoted(command).important()),
                    Message::text(", "),
                );
            }
            Custom::EmptyCharacter => return Message::nil(),
        };
        Message::intersperse(
            items.iter().map(|item| Message::text(*item).important()),
            Message::text(", "),
        )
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
                .with_expected_found(custom.expected(), Message::nil())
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
