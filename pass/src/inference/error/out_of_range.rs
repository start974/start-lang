use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::Unsigned;
use ir::location::{Span, Spanned};
use num_bigint::BigUint;

/// the number `value` is above the largest type, so no type is found for it
/// (002)
#[derive(Debug, Clone)]
pub struct OutOfRange {
    span: Span,
    value: BigUint,
}

impl OutOfRange {
    pub(in crate::inference) fn new(value: BigUint, span: Span) -> Self {
        OutOfRange { span, value }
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
        2
    }

    fn title(&self) -> Message {
        Message::text("Number out of range.")
    }

    fn text(&self) -> Message {
        Message::text("The number ")
            .append(Message::text(self.value.to_string()).important())
            .with_text(" does not fit ")
            .append(Message::text(Unsigned::U128.source_name()).important())
            .with_text(", the largest type, so it has none.")
    }

    fn expected(&self) -> Message {
        Message::text(format!("a number up to {}", Unsigned::U128.max()))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        Message::text("the definition has no type")
    }

    fn help(&self) -> Message {
        Message::text("write a number up to ")
            .append(Message::text(Unsigned::U128.max().to_string()).important())
    }
}
