//! The errors of the LSP: the common ones (the kind of a document), then
//! every pass on its text.

use diagnostic::Diagnostic;
use location::Spanned;
use pass::{common, inference, lexing, lowering, parsing, resolution, type_checking};

// ============================================================================
// Error
// ============================================================================

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the extension of the document gives no kind (102)
    Common(common::Error),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    Inference(inference::Error),
    TypeChecking(type_checking::Error),
}

// ============================================================================
// Conversions
// ============================================================================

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

impl From<inference::Error> for Error {
    fn from(err: inference::Error) -> Self {
        Error::Inference(err)
    }
}

impl From<type_checking::Error> for Error {
    fn from(err: type_checking::Error) -> Self {
        Error::TypeChecking(err)
    }
}
