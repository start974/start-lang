//! A command in a file of code (401).

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// an error of the lowering: a command (`#eval`, `#check`, `#help`) in a
/// file of code (401)
#[derive(Debug, Clone)]
pub struct Error {
    span: Span,
}

impl Error {
    /// the command at `span`, in a file of code
    pub(super) fn command_outside_a_sandbox(span: Span) -> Self {
        Error { span }
    }
}

impl Spanned for Error {
    fn span(&self) -> Span {
        self.span
    }
}

/// the tag of the errors of this pass
const TAG: &str = "LOW";

impl Diagnostic for Error {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Command outside a sandbox.")
    }

    fn text(&self) -> Message {
        Message::text("A file of code (`.scod`) has no command.")
    }

    fn recovery(&self) -> Message {
        Message::text("the command is left out")
    }

    fn help(&self) -> Message {
        Message::text("write the commands (`#eval`, `#check`, `#help`) in a `.snbx`, or in the TUI")
    }
}
