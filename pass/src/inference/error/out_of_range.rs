use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::builtin::{Integer, Signed, Unsigned};
use ir::location::{Span, Spanned};
use num_bigint::BigInt;

/// the number `value` does not fit the integer type `ty` expected, or if there
/// is none, is above the largest type or below the smallest, so no type is
/// found for it (002)
#[derive(Debug, Clone)]
pub struct OutOfRange {
    span: Span,
    value: BigInt,
    /// the type expected, none if the number has no type to be found
    ty: Option<Integer>,
}

impl OutOfRange {
    pub(in crate::inference) fn new(value: BigInt, ty: Option<Integer>, span: Span) -> Self {
        OutOfRange { span, value, ty }
    }

    /// the smallest and the largest value of the type expected, or of the
    /// types that exist
    fn range(&self) -> (BigInt, BigInt) {
        match self.ty {
            Some(ty) => (BigInt::from(ty.min()), BigInt::from(ty.max())),
            None => (
                BigInt::from(Signed::I128.min()),
                BigInt::from(Unsigned::U128.max()),
            ),
        }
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
        let text =
            Message::text("The number ").append(Message::text(self.value.to_string()).important());
        match self.ty {
            Some(ty) => text
                .with_text(" does not fit ")
                .append(Message::text(ty.source_name()).important())
                .with_text("."),
            None => text
                .with_text(" is out of ")
                .append(Message::text(Signed::I128.source_name()).important())
                .with_text(" and ")
                .append(Message::text(Unsigned::U128.source_name()).important())
                .with_text(", the largest types, so it has none."),
        }
    }

    fn expected(&self) -> Message {
        let (min, max) = self.range();
        Message::text(format!("a number from {min} to {max}"))
    }

    fn found(&self) -> Message {
        Message::text(self.value.to_string())
    }

    fn recovery(&self) -> Message {
        match self.ty {
            Some(_) => Message::text("the number has no type"),
            None => Message::text("the definition has no type"),
        }
    }

    fn help(&self) -> Message {
        let (min, max) = self.range();
        let help = Message::text("write a number from ")
            .append(Message::text(min.to_string()).important())
            .with_text(" to ")
            .append(Message::text(max.to_string()).important());
        match self.ty {
            Some(_) => help.with_text(", or another type"),
            None => help,
        }
    }
}
