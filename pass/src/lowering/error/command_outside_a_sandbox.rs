//! A command in a file of code (002).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// an error of the lowering: a command (`#eval`, `#check`, `#help`) in a
/// file of code (002)
#[derive(Debug, Clone)]
pub struct CommandOutsideASandbox {
    span: Span,
}

impl CommandOutsideASandbox {
    /// the command at `span`, in a file of code
    pub(in crate::lowering) fn new(span: Span) -> Self {
        CommandOutsideASandbox { span }
    }
}

impl Spanned for CommandOutsideASandbox {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for CommandOutsideASandbox {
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
