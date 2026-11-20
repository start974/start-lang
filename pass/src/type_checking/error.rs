//! Diagnostics of the typing errors (codes 7xx; 501, an unknown name, is
//! found by the resolution).

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use ir::tir;

/// an error of the type checking: the type `found` restricted to the
/// incompatible type `expected`, written at `span` (701)
#[derive(Debug, Clone)]
pub struct Error {
    expected: tir::Type,
    found: tir::Type,
    span: Span,
    /// the error of a definition: its command is left out
    left_out: bool,
}

/// the type `found` was restricted to the incompatible type `expected`,
/// written at `span`
pub fn unexpected_type(expected: &tir::Type, found: &tir::Type, span: Span) -> Error {
    Error {
        expected: expected.clone(),
        found: found.clone(),
        span,
        left_out: false,
    }
}

impl Error {
    /// the error of a definition: its command is left out
    pub(super) fn left_out(self) -> Self {
        Error {
            left_out: true,
            ..self
        }
    }
}

/// `ty`, important: a type unfolded is a built-in type
fn ty(ty: &tir::Type) -> Message {
    match ty {
        tir::Type::Builtin(builtin) => Message::text(builtin.source_name()).important(),
    }
}

impl Spanned for Error {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for Error {
    fn tag(&self) -> &'static str {
        "TYP"
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Type mismatch.")
    }

    fn text(&self) -> Message {
        Message::text("Found type ")
            .append(ty(&self.found))
            .with_text(".")
    }

    fn expected(&self) -> Message {
        ty(&self.expected)
    }

    fn found(&self) -> Message {
        ty(&self.found)
    }

    fn recovery(&self) -> Message {
        match self.left_out {
            true => Message::text("the command is left out"),
            false => Message::nil(),
        }
    }

    fn help(&self) -> Message {
        Message::text("change this expression so that its type is ")
            .append(ty(&self.expected))
            .with_text(", not ")
            .append(ty(&self.found))
    }
}
