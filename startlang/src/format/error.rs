//! The errors of `startlang format`: the common ones (its file), then the
//! passes it chains.

use diagnostic::Diagnostic;
use location::Spanned;
use pass::{common, lexing, parsing};

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// reading or writing the file (101, 102, 103)
    Common(common::Error),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
}

impl From<common::Error> for Error {
    fn from(err: common::Error) -> Self {
        Error::Common(err)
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
