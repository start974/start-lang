//! The errors of the lowering: one module per kind, each a `Diagnostic`.

mod decimal_out_of_range;
mod main_more_than_once;
mod out_of_range;

pub use decimal_out_of_range::DecimalOutOfRange;
pub use main_more_than_once::MainMoreThanOnce;
pub use out_of_range::OutOfRange;

use diagnostic::Diagnostic;
use location::Spanned;

/// the tag of the errors of this pass
const TAG: &str = "LOW";

/// an error of the lowering: each kind a `Diagnostic` of its own
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a `main` after the first one in a file of code (006)
    MainMoreThanOnce(MainMoreThanOnce),
    /// a number that does not fit the type of its suffix (004)
    OutOfRange(OutOfRange),
    /// a decimal number infinite in the type of its suffix (005)
    DecimalOutOfRange(DecimalOutOfRange),
}
