//! The errors of `startlang run`: its file (101, 102), then every pass it
//! chains.

use crate::error::{ReadFile, UnknownExtension};
use diagnostic::Diagnostic;
use location::Spanned;
use pass::{lexing, lowering, parsing, resolution, type_checking};

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the file cannot be read (101)
    ReadFile(ReadFile),
    /// the extension of the file gives no kind (102)
    UnknownExtension(UnknownExtension),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    TypeChecking(type_checking::Error),
}

impl From<ReadFile> for Error {
    fn from(err: ReadFile) -> Self {
        Error::ReadFile(err)
    }
}

impl From<UnknownExtension> for Error {
    fn from(err: UnknownExtension) -> Self {
        Error::UnknownExtension(err)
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
