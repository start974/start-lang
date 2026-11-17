//! The errors of the lexing: one module per kind, each a `Diagnostic`.

mod custom;
mod unexpected;

pub(super) use custom::Custom;
pub use custom::CustomError;
pub(super) use unexpected::TOKEN;
pub use unexpected::Unexpected;

use crate::lexing::ErrorChumsky;
use chumsky::error::RichReason;
use errors::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// an error of the lexing: each kind a `Diagnostic` of its own
#[derive(Debug, Clone)]
pub enum Error {
    /// reported by the lexer itself (202–208)
    Custom(CustomError),
    /// a character that starts no token (201), or the end of input
    Unexpected(Unexpected),
}

impl Error {
    /// `err`, an error of chumsky in the lexing of `source`
    pub(super) fn of(err: &ErrorChumsky<'_>, source: &str) -> Self {
        match err.reason() {
            RichReason::Custom(msg) => Error::Custom(CustomError::of(err, msg, source)),
            RichReason::ExpectedFound { .. } => Error::Unexpected(Unexpected::of(err)),
        }
    }
}

impl Spanned for Error {
    fn span(&self) -> Span {
        match self {
            Error::Custom(error) => error.span(),
            Error::Unexpected(error) => error.span(),
        }
    }
}

impl Diagnostic for Error {
    fn code(&self) -> i32 {
        match self {
            Error::Custom(error) => error.code(),
            Error::Unexpected(error) => error.code(),
        }
    }

    fn title(&self) -> Message {
        match self {
            Error::Custom(error) => error.title(),
            Error::Unexpected(error) => error.title(),
        }
    }

    fn text(&self) -> Message {
        match self {
            Error::Custom(error) => error.text(),
            Error::Unexpected(error) => error.text(),
        }
    }

    fn expected(&self) -> Message {
        match self {
            Error::Custom(error) => error.expected(),
            Error::Unexpected(error) => error.expected(),
        }
    }

    fn found(&self) -> Message {
        match self {
            Error::Custom(error) => error.found(),
            Error::Unexpected(error) => error.found(),
        }
    }

    fn recovery(&self) -> Message {
        match self {
            Error::Custom(error) => error.recovery(),
            Error::Unexpected(error) => error.recovery(),
        }
    }

    fn help(&self) -> Message {
        match self {
            Error::Custom(error) => error.help(),
            Error::Unexpected(error) => error.help(),
        }
    }
}
