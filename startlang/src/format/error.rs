//! The errors of `startlang format`: its file (101, 102, 121), then the
//! passes it chains.

use crate::error::{ReadFile, UnknownExtension, WriteFile};
use diagnostic::Diagnostic;
use location::Spanned;
use pass::{lexing, parsing};

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the file cannot be read (101)
    ReadFile(ReadFile),
    /// the extension of the file gives no kind (102)
    UnknownExtension(UnknownExtension),
    /// the file cannot be written (121)
    WriteFile(WriteFile),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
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

impl From<WriteFile> for Error {
    fn from(err: WriteFile) -> Self {
        Error::WriteFile(err)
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
