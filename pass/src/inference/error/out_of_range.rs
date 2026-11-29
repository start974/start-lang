use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::{Signed, Unsigned};
use ir::location::{Span, Spanned};
use num_bigint::BigInt;

/// the number `value` is above the largest type or below the smallest, so no
/// type is found for it (002)
#[derive(Debug, Clone)]
pub struct OutOfRange {
    span: Span,
    value: BigInt,
}

impl OutOfRange {
    pub(in crate::inference) fn new(value: BigInt, span: Span) -> Self {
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
            .with_text(" is out of ")
            .append(Message::text(Signed::I128.source_name()).important())
            .with_text(" and ")
            .append(Message::text(Unsigned::U128.source_name()).important())
            .with_text(", the largest types, so it has none.")
    }

    fn expected(&self) -> Message {
        Message::text(format!(
            "a number from {} to {}",
            Signed::I128.min(),
            Unsigned::U128.max()
        ))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        Message::text("the definition has no type")
    }

    fn help(&self) -> Message {
        Message::text("write a number from ")
            .append(Message::text(Signed::I128.min().to_string()).important())
            .with_text(" to ")
            .append(Message::text(Unsigned::U128.max().to_string()).important())
    }
}
