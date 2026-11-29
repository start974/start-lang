//! The errors of the lowering: one module per kind, each a `Diagnostic`.

mod command_outside_a_sandbox;
mod work_in_progress;

pub use command_outside_a_sandbox::CommandOutsideASandbox;
pub use work_in_progress::WorkInProgress;

use diagnostic::Diagnostic;
use location::Spanned;

/// the tag of the errors of this pass
const TAG: &str = "LOW";

/// an error of the lowering: each kind a `Diagnostic` of its own
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a command in a file of code (002)
    CommandOutsideASandbox(CommandOutsideASandbox),
    /// a unary minus on something other than a number (003)
    WorkInProgress(WorkInProgress),
}
