//! A `main` after the first one of a file of code (004).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

// ============================================================================
// Main More Than Once
// ============================================================================

/// an error of the lowering: a `main` after the first one in a file of code (004), which
/// has one entry point
#[derive(Debug, Clone)]
pub struct MainMoreThanOnce {
    span: Span,
}

impl MainMoreThanOnce {
    /// the extra `main`, at `span`
    pub(in crate::lowering) fn new(span: Span) -> Self {
        MainMoreThanOnce { span }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for MainMoreThanOnce {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for MainMoreThanOnce {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        4
    }

    fn title(&self) -> Message {
        Message::text("Main more than once.")
    }

    fn text(&self) -> Message {
        Message::text("A file of code has one `main`: this one comes after the first.")
    }

    fn recovery(&self) -> Message {
        Message::text("the extra `main` is left out")
    }

    fn help(&self) -> Message {
        Message::text("remove the extra `main`")
    }
}
