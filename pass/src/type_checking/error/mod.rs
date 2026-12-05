//! The errors of the type checking: a type mismatch (002), a `Diagnostic` of its
//! own.

mod mismatch;

pub use mismatch::Mismatch;

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use ir::tir;

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "TYP";

// ============================================================================
// Left out
// ============================================================================

/// an error of a definition: its command is left out
pub(super) trait LeftOut {
    /// `self`, the error of a definition
    fn left_out(self) -> Self;

    /// whether it is the error of a definition
    fn is_left_out(&self) -> bool;

    /// how the type checking went on: nothing for an error of an expression
    fn recovery(&self) -> Message {
        match self.is_left_out() {
            true => Message::text("the command is left out"),
            false => Message::nil(),
        }
    }
}

// ============================================================================
// Error
// ============================================================================

/// an error of the type checking: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the type of an expression is not the one expected (002)
    Mismatch(Mismatch),
}

/// the type `found` was restricted to the incompatible type `expected`,
/// written at `span`
pub fn unexpected_type(expected: &tir::Type, found: &tir::Type, span: Span) -> Error {
    Mismatch::new(*expected, *found, span).into()
}

// ============================================================================
// Conversions
// ============================================================================

impl From<Mismatch> for Error {
    fn from(err: Mismatch) -> Self {
        Error::Mismatch(err)
    }
}

impl LeftOut for Error {
    fn left_out(self) -> Self {
        match self {
            Error::Mismatch(err) => err.left_out().into(),
        }
    }

    fn is_left_out(&self) -> bool {
        match self {
            Error::Mismatch(err) => err.is_left_out(),
        }
    }
}
