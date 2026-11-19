//! The errors of every pass in one type: for a tool, or a test, that chains
//! the passes.

use crate::{lexing, lowering, parsing, resolution, type_checking};
use diagnostic::Diagnostic;
use location::Spanned;

/// an error of a pass: the variant of its pass, giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    TypeChecking(type_checking::Error),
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
