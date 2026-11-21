use super::LeftOut;
use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use ir::tir;

/// the type `found` restricted to the incompatible type `expected` (002)
#[derive(Debug, Clone)]
pub struct Mismatch {
    span: Span,
    /// the error of a definition: its command is left out
    left_out: bool,
    expected: tir::Type,
    found: tir::Type,
}

impl Mismatch {
    pub(super) fn new(expected: tir::Type, found: tir::Type, span: Span) -> Self {
        Mismatch {
            span,
            left_out: false,
            expected,
            found,
        }
    }
}

/// `ty`, important: a type unfolded is a built-in type
fn ty(ty: &tir::Type) -> Message {
    match ty {
        tir::Type::Builtin(builtin) => Message::text(builtin.source_name()).important(),
    }
}

impl LeftOut for Mismatch {
    fn left_out(self) -> Self {
        Mismatch {
            left_out: true,
            ..self
        }
    }

    fn is_left_out(&self) -> bool {
        self.left_out
    }
}

impl Spanned for Mismatch {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for Mismatch {
    fn tag(&self) -> &'static str {
        TAG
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
        LeftOut::recovery(self)
    }

    fn help(&self) -> Message {
        Message::text("change this expression so that its type is ")
            .append(ty(&self.expected))
            .with_text(", not ")
            .append(ty(&self.found))
    }
}
