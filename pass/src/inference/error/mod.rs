//! Diagnostics of the inference errors: a number that no type holds (002),
//! each a `Diagnostic` of its own.

mod out_of_range;

pub use out_of_range::OutOfRange;

use diagnostic::Diagnostic;
use location::Spanned;

/// the tag of the errors of this pass
const TAG: &str = "INF";

/// an error of the inference: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a number above the largest type: it has none to be found (002)
    OutOfRange(OutOfRange),
}

impl From<OutOfRange> for Error {
    fn from(err: OutOfRange) -> Self {
        Error::OutOfRange(err)
    }
}
