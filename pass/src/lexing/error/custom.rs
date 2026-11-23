//! The errors the lexer reports itself (202–210).

use super::TAG;
use crate::lexing::ErrorChumsky;
use crate::lexing::base::Base;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Unsigned;
use ir::location::{Span, Spanned};
use ir::token;

/// the errors `lexing` reports itself (`Rich::custom`, which only carries
/// its message): each says how the lexer went on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::lexing) enum Custom {
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    InvalidEscape,
    /// the comment ends at the end of the file
    CommentNotClosed,
    /// a number of `Base` without digit: the number is read as 0
    WithoutDigit(Base),
    /// a character of a number not a digit of its `Base`: the number is read
    /// up to it
    InvalidDigit(Base),
    /// a number above the largest value of the type of its suffix: the number
    /// is read as the largest value of the type
    TooLarge(Unsigned),
    /// the character is kept
    UnescapedCharacter,
    /// the character is replaced by `REPLACEMENT_CHARACTER`
    EmptyCharacter,
    /// the command is skipped
    UnknownCommand,
}

impl Custom {
    const ALL: [Custom; 18] = [
        Custom::InvalidEscape,
        Custom::CommentNotClosed,
        Custom::WithoutDigit(Base::Hex),
        Custom::WithoutDigit(Base::Oct),
        Custom::WithoutDigit(Base::Bin),
        Custom::InvalidDigit(Base::Hex),
        Custom::InvalidDigit(Base::Oct),
        Custom::InvalidDigit(Base::Bin),
        Custom::InvalidDigit(Base::Dec),
        Custom::TooLarge(Unsigned::U8),
        Custom::TooLarge(Unsigned::U16),
        Custom::TooLarge(Unsigned::U32),
        Custom::TooLarge(Unsigned::U64),
        Custom::TooLarge(Unsigned::U128),
        Custom::TooLarge(Unsigned::Usize),
        Custom::UnescapedCharacter,
        Custom::EmptyCharacter,
        Custom::UnknownCommand,
    ];

    /// its code: one per kind of error, in the order of the lexer (`LEX-002`, a
    /// character that starts no token, is not a `Custom`)
    fn code(self) -> u8 {
        match self {
            Custom::UnknownCommand => 3,
            Custom::CommentNotClosed => 4,
            Custom::WithoutDigit(_) => 5,
            Custom::InvalidDigit(_) => 6,
            Custom::InvalidEscape => 7,
            Custom::UnescapedCharacter => 8,
            Custom::EmptyCharacter => 9,
            Custom::TooLarge(_) => 10,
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
            Custom::TooLarge(_) => "Number too large",
        }
    }

    pub(in crate::lexing) fn message(self) -> String {
        match self {
            Custom::InvalidEscape => "invalid escape character".into(),
            Custom::CommentNotClosed => "comment not closed".into(),
            Custom::WithoutDigit(base) => format!("{} number without digit", base.name()),
            Custom::InvalidDigit(base) => format!("invalid {} digit", base.name()),
            Custom::UnescapedCharacter => "unescaped character".into(),
            Custom::EmptyCharacter => "empty character".into(),
            Custom::UnknownCommand => "unknown command".into(),
            Custom::TooLarge(ty) => format!("number above the largest {}", ty.source_name()),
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
            Custom::TooLarge(_) => "the number is read as the largest of its type",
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
            Custom::TooLarge(ty) => Message::text(format!(
                "write a number up to {}, or a larger suffix",
                ty.max()
            )),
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
                return Message::items(
                    token::Symbol::COMMANDS.map(|command| format!("\"{command}\"")),
                );
            }
            Custom::EmptyCharacter | Custom::TooLarge(_) => return Message::nil(),
        };
        Message::items(items)
    }

    /// what was found instead, the text of the error: only for a digit,
    /// the others say it in their message
    fn found(self, text: &str) -> Message {
        match self {
            Custom::InvalidDigit(_) => Message::items([format!("\"{text}\"")]),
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

/// an error the lexer reports itself (202–210), with the text it covers
#[derive(Debug, Clone)]
pub struct CustomError {
    custom: Custom,
    span: Span,
    text: String,
}

impl CustomError {
    /// `err`, an error of chumsky made from the message of a `Custom`, in
    /// the lexing of `source`
    pub(super) fn of(err: &ErrorChumsky<'_>, message: &str, source: &str) -> Self {
        CustomError {
            custom: Custom::of(message),
            span: crate::utils::chumsky_span::span(*err.span()),
            text: source[err.span().start..err.span().end].to_string(),
        }
    }
}

impl Spanned for CustomError {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for CustomError {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        self.custom.code()
    }

    fn title(&self) -> Message {
        Message::text(self.custom.title())
    }

    fn text(&self) -> Message {
        Message::text(self.custom.message()).with_text(".")
    }

    fn expected(&self) -> Message {
        self.custom.expected()
    }

    fn found(&self) -> Message {
        self.custom.found(&self.text)
    }

    fn recovery(&self) -> Message {
        Message::text(self.custom.recovery())
    }

    fn help(&self) -> Message {
        self.custom.help()
    }
}
