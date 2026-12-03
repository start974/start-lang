//! A second `main` in a file of code (006).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// an error of the lowering: a second `main` in a file of code (006), which
/// has one entry point
#[derive(Debug, Clone)]
pub struct MainTwice {
    span: Span,
}

impl MainTwice {
    /// the second `main`, at `span`
    pub(in crate::lowering) fn new(span: Span) -> Self {
        MainTwice { span }
    }
}

impl Spanned for MainTwice {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for MainTwice {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        6
    }

    fn title(&self) -> Message {
        Message::text("Main twice.")
    }

    fn text(&self) -> Message {
        Message::text("A file of code has one `main`: this one comes after the first.")
    }

    fn recovery(&self) -> Message {
        Message::text("the second `main` is left out")
    }

    fn help(&self) -> Message {
        Message::text("remove one of the two `main`")
    }
}
