//! An integer that does not fit its type (002).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Integer;
use ir::location::{Span, Spanned};
use num_bigint::BigInt;

// ============================================================================
// Number Out Of Range
// ============================================================================

/// the number `value` does not fit the integer type `ty`, the one written for
/// it or given by default, `i32` (002)
#[derive(Debug, Clone)]
pub struct NumberOutOfRange {
    pub span: Span,
    pub value: BigInt,
    pub ty: Integer,
}

impl NumberOutOfRange {
    /// the smallest and the largest value of the type
    fn range(&self) -> (BigInt, BigInt) {
        (BigInt::from(self.ty.min()), BigInt::from(self.ty.max()))
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for NumberOutOfRange {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for NumberOutOfRange {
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
            .with_text(".")
    }

    fn expected(&self) -> Message {
        let (min, max) = self.range();
        Message::text(format!("a number from {min} to {max}"))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        Message::text("the number has no type")
    }

    fn help(&self) -> Message {
        let (min, max) = self.range();
        Message::text("write a number from ")
            .append(Message::text(min.to_string()).important())
            .with_text(" to ")
            .append(Message::text(max.to_string()).important())
            .with_text(", or another type")
    }
}
