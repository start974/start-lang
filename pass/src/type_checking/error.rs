//! Diagnostics of the typing errors (codes 7xx; 501, an unknown name, is
//! found by the resolution).

use diagnostic::{Error, Message};
use ir::location::Span;
use ir::tir;

/// `ty`, important: a type unfolded is a built-in type
fn ty(ty: &tir::Type) -> Message {
    match ty {
        tir::Type::Builtin(builtin) => Message::text(builtin.source_name()).important(),
    }
}

/// the type `found` was restricted to the incompatible type `expected`,
/// written at `span`
pub fn unexpected_type(expected: &tir::Type, found: &tir::Type, span: Span) -> Error {
    let expected = ty(expected);
    let found = ty(found);
    Error::new(701, Message::text("Type mismatch."))
        .with_span(span)
        .with_text(
            Message::text("Found type ")
                .append(found.clone())
                .with_text("."),
        )
        .with_expected(expected.clone())
        .with_found(found.clone())
        .with_help(
            Message::text("change this expression so that its type is ")
                .append(expected)
                .with_text(", not ")
                .append(found),
        )
}
