//! The errors of `startlang tui`: no terminal (131), then every pass on an
//! input.

use crate::error::NoTerminal;
use diagnostic::Diagnostic;
use location::Spanned;
use pass::{lexing, lowering, parsing, resolution, type_checking};

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// started without a terminal (131)
    NoTerminal(NoTerminal),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    TypeChecking(type_checking::Error),
}

impl From<NoTerminal> for Error {
    fn from(err: NoTerminal) -> Self {
        Error::NoTerminal(err)
    }
}

impl From<lexing::Error> for Error {
    fn from(err: lexing::Error) -> Self {
        Error::Lexing(err)
    }
}

impl From<parsing::Error> for Error {
    fn from(err: parsing::Error) -> Self {
        Error::Parsing(err)
    }
}

impl From<lowering::Error> for Error {
    fn from(err: lowering::Error) -> Self {
        Error::Lowering(err)
    }
}

impl From<resolution::Error> for Error {
    fn from(err: resolution::Error) -> Self {
        Error::Resolution(err)
    }
}

impl From<type_checking::Error> for Error {
    fn from(err: type_checking::Error) -> Self {
        Error::TypeChecking(err)
    }
}
