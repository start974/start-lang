//! A name of the other kind: a type used as an expression, or the other way
//! round (503).

use super::REPLACED;
use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

// ============================================================================
// Wrong Kind
// ============================================================================

/// `name` is `found`, used as `expected` (503)
#[derive(Debug, Clone)]
pub struct WrongKind {
    name: String,
    found: &'static str,
    expected: &'static str,
    span: Span,
}

impl WrongKind {
    /// `name` is a type, where an expression is expected
    pub(in crate::resolution) fn type_used_as_expression(name: &str, span: Span) -> Self {
        Self::new(name, "a type", "an expression", span)
    }

    /// `name` is an expression, where a type is expected
    pub(in crate::resolution) fn expression_used_as_type(name: &str, span: Span) -> Self {
        Self::new(name, "an expression", "a type", span)
    }

    fn new(name: &str, found: &'static str, expected: &'static str, span: Span) -> Self {
        WrongKind {
            name: name.to_string(),
            found,
            expected,
            span,
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for WrongKind {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for WrongKind {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        3
    }

    fn title(&self) -> Message {
        Message::text("Wrong kind of name.")
    }

    fn text(&self) -> Message {
        Message::text(&self.name)
            .important()
            .with_text(format!(" is {}, used as {}.", self.found, self.expected))
    }

    fn recovery(&self) -> Message {
        Message::text(REPLACED)
    }

    fn help(&self) -> Message {
        Message::text("write ")
            .append(Message::text(self.expected))
            .with_text(" here")
    }
}
