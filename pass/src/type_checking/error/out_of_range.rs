use super::LeftOut;
use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Unsigned;
use ir::location::{Span, Spanned};
use num_bigint::BigUint;

/// the number `value` does not fit the type `ty` (003)
#[derive(Debug, Clone)]
pub struct OutOfRange {
    span: Span,
    /// the error of a definition: its command is left out
    left_out: bool,
    value: BigUint,
    ty: Unsigned,
}

impl OutOfRange {
    pub(super) fn new(value: BigUint, ty: Unsigned, span: Span) -> Self {
        OutOfRange {
            span,
            left_out: false,
            value,
            ty,
        }
    }
}

impl LeftOut for OutOfRange {
    fn left_out(self) -> Self {
        OutOfRange {
            left_out: true,
            ..self
        }
    }

    fn is_left_out(&self) -> bool {
        self.left_out
    }
}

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
        3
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
        Message::text(format!("a number up to {}", self.ty.max()))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        LeftOut::recovery(self)
    }

    fn help(&self) -> Message {
        Message::text("write a number up to ")
            .append(Message::text(self.ty.max().to_string()).important())
            .with_text(", or a larger type")
    }
}
