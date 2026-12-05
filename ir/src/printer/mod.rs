//! Printing shared by every IR: a node builds a document annotated with what
//! each piece is (`Pretty`, in `pretty.rs`, with the `DocBuilder` of
//! `builder.rs`), a `Printer` lays it out and writes each annotated piece with
//! its look (`render.rs`, `stream.rs`; `Plain` and `Display` in `plain.rs` and
//! `display.rs`). Each IR has its own annotations (`annotation.rs`).

mod annotation;
mod builder;
mod display;
mod plain;
mod pretty;
mod primitives;
mod render;
mod stream;

pub(crate) use annotation::impl_annotate;
pub use annotation::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateDocumentation, AnnotateError, AnnotateExpressionVariable,
    AnnotateIdentifier, AnnotateKeyword, AnnotateKind, AnnotateNumber, AnnotateSymbol,
    AnnotateTypeBuiltin, AnnotateTypeVariable,
};
pub use builder::{DocBuilder, WithAux, shortest};
pub use display::Display;
pub use plain::Plain;
pub use pretty::Pretty;
pub use render::Printer;
