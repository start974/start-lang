//! Diagnostics of the inference errors: an integer that does not fit its type
//! (002), a decimal number infinite in its type (003), each a `Diagnostic` of
//! its own.

mod decimal_out_of_range;
mod number_out_of_range;

pub use decimal_out_of_range::DecimalOutOfRange;
pub use number_out_of_range::NumberOutOfRange;

use diagnostic::Diagnostic;
use location::Spanned;

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "INF";

// ============================================================================
// Error
// ============================================================================

/// an error of the inference: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// an integer that does not fit its type, written or `i32` (002)
    NumberOutOfRange(NumberOutOfRange),
    /// a decimal number beyond the largest value of its type (003)
    DecimalOutOfRange(DecimalOutOfRange),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<NumberOutOfRange> for Error {
    fn from(err: NumberOutOfRange) -> Self {
        Error::NumberOutOfRange(err)
    }
}

impl From<DecimalOutOfRange> for Error {
    fn from(err: DecimalOutOfRange) -> Self {
        Error::DecimalOutOfRange(err)
    }
}
