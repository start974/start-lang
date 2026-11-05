//! Diagnostics of the codegen errors (codes 9xx): internal errors, `typing`
//! accepted a program that cannot be generated, so this is a bug of the
//! compiler.

use errors::{Error, Message};
use ir::tir;

/// variable whose definition was never generated
pub fn unknown_identifier(var: &tir::Node<tir::Identifier<tir::ExprId>>) -> Error {
    Error::new(901, Message::text("Internal error."))
        .with_help(Message::text(
            "this is a bug of startlang, please report it",
        ))
        .with_span(var.span)
        .with_text(Message::text(format!(
            "codegen: unknown identifier `{}`",
            var.value
        )))
}
