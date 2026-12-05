//! A number that does not fit the type of its suffix (002).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Integer;
use ir::location::{Span, Spanned};
use num_bigint::BigInt;

// ============================================================================
// Out Of Range
// ============================================================================

/// the number `value` does not fit `ty`, the type of its suffix (002)
#[derive(Debug, Clone)]
pub struct OutOfRange {
    span: Span,
    value: BigInt,
    ty: Integer,
}

impl OutOfRange {
    /// the number `value` at `span`, which does not fit `ty`
    pub(in crate::lowering) fn new(value: BigInt, ty: Integer, span: Span) -> Self {
        OutOfRange { span, value, ty }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for OutOfRange {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for OutOfRange {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        Message::text("Number out of range.")
    }

    fn text(&self) -> Message {
        Message::text("The number ")
            .append(Message::text(self.value.to_string()).important())
            .with_text(" does not fit ")
            .append(Message::text(self.ty.source_name()).important())
            .with_text(", the type of its suffix.")
    }

    fn expected(&self) -> Message {
        Message::text(format!(
            "a number from {} to {}",
            self.ty.min(),
            self.ty.max()
        ))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        Message::text("the number is kept")
    }

    fn help(&self) -> Message {
        Message::text(format!(
            "write a number from {} to {}, or the suffix of a larger type",
            self.ty.min(),
            self.ty.max()
        ))
    }
}
