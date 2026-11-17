use crate::grammar;
use crate::lexing::ErrorChumsky;
use crate::lexing::base::Base;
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
    /// a character of a number not a digit of its `Base`: the number is read
    /// up to it
    InvalidDigit(Base),
    /// the character is kept
    UnescapedCharacter,
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    EmptyCharacter,
    /// the command is skipped
    UnknownCommand,
}

impl Custom {
    const ALL: [Custom; 12] = [
        Custom::InvalidEscape,
        Custom::CommentNotClosed,
        Custom::WithoutDigit(Base::Hex),
        Custom::WithoutDigit(Base::Oct),
        Custom::WithoutDigit(Base::Bin),
        Custom::InvalidDigit(Base::Hex),
        Custom::InvalidDigit(Base::Oct),
        Custom::InvalidDigit(Base::Bin),
        Custom::InvalidDigit(Base::Dec),
        Custom::UnescapedCharacter,
        Custom::EmptyCharacter,
        Custom::UnknownCommand,
    ];

    /// its code: one per kind of error, in the order of the lexer (201, a
    /// character that starts no token, is not a `Custom`)
    fn code(self) -> i32 {
        match self {
            Custom::UnknownCommand => 202,
            Custom::CommentNotClosed => 203,
            Custom::WithoutDigit(_) => 204,
            Custom::InvalidDigit(_) => 205,
            Custom::InvalidEscape => 206,
            Custom::UnescapedCharacter => 207,
            Custom::EmptyCharacter => 208,
        }
    }

    /// its title, the header of the error
    fn title(self) -> &'static str {
        match self {
            Custom::UnknownCommand => "Unknown command",
            Custom::CommentNotClosed => "Comment not closed",
            Custom::WithoutDigit(_) => "Number without digit",
            Custom::InvalidDigit(_) => "Invalid digit",
            Custom::InvalidEscape => "Invalid escape",
            Custom::UnescapedCharacter => "Unescaped character",
            Custom::EmptyCharacter => "Empty character",
        }
    }

    pub(super) fn message(self) -> String {
        match self {
            Custom::InvalidEscape => "invalid escape character".into(),
            Custom::CommentNotClosed => "comment not closed".into(),
            Custom::WithoutDigit(base) => format!("{} number without digit", base.name()),
            Custom::InvalidDigit(base) => format!("invalid {} digit", base.name()),
            Custom::UnescapedCharacter => "unescaped character".into(),
            Custom::EmptyCharacter => "empty character".into(),
            Custom::UnknownCommand => "unknown command".into(),
        }
    }

    fn recovery(self) -> &'static str {
        match self {
            Custom::InvalidEscape => "the escape is replaced by '\u{FFFD}'",
            Custom::CommentNotClosed => "the comment ends at the end of the file",
            Custom::WithoutDigit(_) => "the number is read as 0",
            Custom::InvalidDigit(_) => "the number is read up to it",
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
            Custom::InvalidDigit(_) => {
                Message::text("write only digits of its base, with `_` between them")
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
            Custom::WithoutDigit(base) | Custom::InvalidDigit(base) => base.digits(),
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

    /// what was found instead, the text of the error: only for a digit,
    /// the others say it in their message
    fn found(self, text: &str) -> Message {
        match self {
            Custom::InvalidDigit(_) => Message::quoted(text).important(),
            _ => Message::nil(),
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

/// `err`, an error of the lexing of `source`
pub fn error_lexing(err: &ErrorChumsky<'_>, source: &str) -> Error {
    let span = err.span();
    let error = |code, title| {
        Error::new(code, Message::text(title)).with_span(Span::new(span.start, span.end))
    };
    match err.reason() {
        RichReason::Custom(msg) => {
            let custom = Custom::of(msg);
            error(custom.code(), custom.title())
                .with_text(Message::text(msg).with_text("."))
                .with_expected(custom.expected())
                .with_found(custom.found(&source[span.start..span.end]))
                .with_recovery(Message::text(custom.recovery()))
                .with_help(custom.help())
        }
        // the character is underlined: the text only says what is wrong
        RichReason::ExpectedFound { .. } => {
            let text = match err.found() {
                Some(_) => "unexpected character.",
                None => "unexpected end of input.",
            };
            error(201, "Unexpected character")
                .with_text(Message::text(text))
                .with_expected(expected(err))
                .with_found(found(err))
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
