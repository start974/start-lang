//! A unary minus on something other than a number (003).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// the unary minus is only read on a number for now (003)
#[derive(Debug, Clone)]
pub struct WorkInProgress {
    span: Span,
}

impl WorkInProgress {
    /// the minus at `span`, on something other than a number
    pub(in crate::lowering) fn new(span: Span) -> Self {
        WorkInProgress { span }
    }
}

impl Spanned for WorkInProgress {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for WorkInProgress {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        3
    }

    fn title(&self) -> Message {
        Message::text("Work in progress.")
    }

    fn text(&self) -> Message {
        Message::text("The unary minus is only read on a number for now.")
    }

    fn recovery(&self) -> Message {
        Message::text("the minus is left out")
    }

    fn help(&self) -> Message {
        Message::text("write a number after the minus (`-5`), or leave it out")
    }
}
