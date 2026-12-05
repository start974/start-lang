//! A decimal number infinite in its type (003).

use super::TAG;
use bigdecimal::BigDecimal;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Float;
use ir::location::{Span, Spanned};

// ============================================================================
// Decimal Out Of Range
// ============================================================================

/// the decimal number `value` is infinite in the floating-point type `ty`,
/// written for it or given by default: it has no type (003)
#[derive(Debug, Clone)]
pub struct DecimalOutOfRange {
    pub span: Span,
    pub value: BigDecimal,
    pub ty: Float,
}

impl DecimalOutOfRange {
    /// the largest value of the type, as written
    fn largest(&self) -> String {
        match self.ty {
            Float::F32 => format!("{:e}", f32::MAX),
            Float::F64 => format!("{:e}", f64::MAX),
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for DecimalOutOfRange {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for DecimalOutOfRange {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        3
    }

    fn title(&self) -> Message {
        Message::text("Decimal number out of range.")
    }

    fn text(&self) -> Message {
        Message::text("The number ")
            .append(Message::text(self.value.to_scientific_notation()).important())
            .with_text(" is beyond the largest value of ")
            .append(Message::text(self.ty.source_name()).important())
            .with_text(".")
    }

    fn expected(&self) -> Message {
        Message::text(format!("a number from -{0} to {0}", self.largest()))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_scientific_notation())
    }

    fn recovery(&self) -> Message {
        Message::text("the number has no type")
    }

    fn help(&self) -> Message {
        let help = Message::text("write a number from ")
            .append(Message::text(format!("-{}", self.largest())).important())
            .with_text(" to ")
            .append(Message::text(self.largest()).important());
        match self.ty {
            Float::F32 => help.with_text(", or the type f64"),
            Float::F64 => help,
        }
    }
}
