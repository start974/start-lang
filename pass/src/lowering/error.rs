use diagnostic::{Error, Message};
use ir::location::Span;

/// a command (`#eval`, `#check`, `#help`), at `span`, in a file of code
pub fn command_outside_a_sandbox(span: Span) -> Error {
    Error::new(401, Message::text("Command outside a sandbox."))
        .with_span(span)
        .with_text(Message::text("A file of code (`.scod`) has no command."))
        .with_recovery(Message::text("the command is left out"))
        .with_help(Message::text(
            "write the commands (`#eval`, `#check`, `#help`) in a `.snbx`, or in the TUI",
        ))
}
