//! Diagnostics of the typing errors: a type mismatch (002), a number out of
//! range (003), each a `Diagnostic` of its own.

mod mismatch;
mod out_of_range;

pub use mismatch::Mismatch;
pub use out_of_range::OutOfRange;

use diagnostic::{Diagnostic, Message};
use ir::builtin::Unsigned;
use ir::location::{Span, Spanned};
use ir::tir;
use num_bigint::BigUint;

/// the tag of the errors of this pass
const TAG: &str = "TYP";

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

/// an error of the type checking: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the type of an expression is not the one expected (002)
    Mismatch(Mismatch),
    /// a number does not fit the type expected (003)
    OutOfRange(OutOfRange),
}

/// the type `found` was restricted to the incompatible type `expected`,
/// written at `span`
pub fn unexpected_type(expected: &tir::Type, found: &tir::Type, span: Span) -> Error {
    Mismatch::new(*expected, *found, span).into()
}

/// the number `value`, written at `span`, is above the largest of `ty`
pub fn out_of_range(value: BigUint, ty: Unsigned, span: Span) -> Error {
    OutOfRange::new(value, ty, span).into()
}

impl From<Mismatch> for Error {
    fn from(err: Mismatch) -> Self {
        Error::Mismatch(err)
    }
}

impl From<OutOfRange> for Error {
    fn from(err: OutOfRange) -> Self {
        Error::OutOfRange(err)
    }
}

impl LeftOut for Error {
    fn left_out(self) -> Self {
        match self {
            Error::Mismatch(err) => err.left_out().into(),
            Error::OutOfRange(err) => err.left_out().into(),
        }
    }

    fn is_left_out(&self) -> bool {
        match self {
            Error::Mismatch(err) => err.is_left_out(),
            Error::OutOfRange(err) => err.is_left_out(),
        }
    }
}
