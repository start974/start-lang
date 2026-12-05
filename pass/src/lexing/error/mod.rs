//! The errors of the lexing: one module per kind, each a `Diagnostic`.

mod custom;
mod unexpected;

pub(super) use custom::Custom;
pub use custom::CustomError;
pub(super) use unexpected::TOKEN;
pub use unexpected::Unexpected;

use crate::lexing::ErrorChumsky;
use chumsky::error::RichReason;
use diagnostic::Diagnostic;
use location::Spanned;

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "LEX";

// ============================================================================
// Error
// ============================================================================

/// an error of the lexing: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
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
