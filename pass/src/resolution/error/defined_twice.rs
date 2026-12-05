//! A name defined a second time in a file of code (504).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

// ============================================================================
// Defined Twice
// ============================================================================

/// `name`, at `span`, defined a second time in a file where a name is
/// defined once (`Code`) (504)
#[derive(Debug, Clone)]
pub struct DefinedTwice {
    name: String,
    span: Span,
}

impl DefinedTwice {
    pub(in crate::resolution) fn new(name: &str, span: Span) -> Self {
        DefinedTwice {
            name: name.to_string(),
            span,
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for DefinedTwice {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for DefinedTwice {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        4
    }

    fn title(&self) -> Message {
        Message::text("Name defined twice.")
    }

    fn text(&self) -> Message {
        Message::text(&self.name)
            .important()
            .with_text(" is already defined in this file.")
    }

    fn recovery(&self) -> Message {
        Message::text("the definition is left out, its uses are not checked")
    }

    fn help(&self) -> Message {
        Message::text("rename one of the two definitions")
    }
}
