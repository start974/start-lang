//! The errors of the lowering: one module per kind, each a `Diagnostic`.

mod command_outside_a_sandbox;
mod decimal_out_of_range;
mod main_in_a_sandbox;
mod main_twice;
mod out_of_range;

pub use command_outside_a_sandbox::CommandOutsideASandbox;
pub use decimal_out_of_range::DecimalOutOfRange;
pub use main_in_a_sandbox::MainInASandbox;
pub use main_twice::MainTwice;
pub use out_of_range::OutOfRange;

use diagnostic::Diagnostic;
use location::Spanned;

/// the tag of the errors of this pass
const TAG: &str = "LOW";

/// an error of the lowering: each kind a `Diagnostic` of its own
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a command in a file of code (002)
    CommandOutsideASandbox(CommandOutsideASandbox),
    /// a `main` in a sandbox (003)
    MainInASandbox(MainInASandbox),
    /// a second `main` in a file of code (006)
    MainTwice(MainTwice),
    /// a number that does not fit the type of its suffix (004)
    OutOfRange(OutOfRange),
    /// a decimal number infinite in the type of its suffix (005)
    DecimalOutOfRange(DecimalOutOfRange),
}
