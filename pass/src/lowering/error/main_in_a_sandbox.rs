//! A `main` in a sandbox (003).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// an error of the lowering: `main` in a sandbox (003), which is never run
/// as a program
#[derive(Debug, Clone)]
pub struct MainInASandbox {
    span: Span,
}

impl MainInASandbox {
    /// the `main` at `span`, in a sandbox
    pub(in crate::lowering) fn new(span: Span) -> Self {
        MainInASandbox { span }
    }
}

impl Spanned for MainInASandbox {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for MainInASandbox {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        3
    }

    fn title(&self) -> Message {
        Message::text("Main in a sandbox.")
    }

    fn text(&self) -> Message {
        Message::text("A sandbox (`.snbx`) is not a program: it has no `main`.")
    }

    fn recovery(&self) -> Message {
        Message::text("the `main` is left out")
    }

    fn help(&self) -> Message {
        Message::text("write `main` in a `.scod`, or remove it")
    }
}
