//! A name that resolves to no definition (501).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

// ============================================================================
// Expected
// ============================================================================

/// what a name is expected to be, where it is used
#[derive(Debug, Clone, Copy)]
pub enum Expected {
    Any,
    Expression,
    Type,
}

// ============================================================================
// Not Found
// ============================================================================

/// no definition named `name` is visible (501)
#[derive(Debug, Clone)]
pub struct NotFound {
    name: String,
    expected: Expected,
    span: Span,
    /// what is done with the name or its command
    recovery: &'static str,
}

impl NotFound {
    /// `name`, at `span`, `expected` there, done with as `recovery` says
    pub(in crate::resolution) fn new(
        name: &str,
        expected: Expected,
        span: Span,
        recovery: &'static str,
    ) -> Self {
        NotFound {
            name: name.to_string(),
            expected,
            span,
            recovery,
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for NotFound {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for NotFound {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Name not found.")
    }

    fn text(&self) -> Message {
        Message::text(match self.expected {
            // `help` takes both kinds
            Expected::Any => "Name ",
            Expected::Expression => "Variable ",
            Expected::Type => "Type ",
        })
        .append(Message::text(&self.name).important())
        .with_text(" not found.")
    }

    fn recovery(&self) -> Message {
        Message::text(self.recovery)
    }

    fn help(&self) -> Message {
        Message::text("define ")
            .append(Message::text(&self.name).important())
            .with_text(" before this use, or check its spelling")
    }
}
