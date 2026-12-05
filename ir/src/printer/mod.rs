//! Printing shared by every IR: a node builds a document annotated with what
//! each piece is (`Pretty`, in `pretty.rs`, with the `DocBuilder` of
//! `builder.rs`), a `Printer` lays it out and writes each annotated piece with
//! its look (`render.rs`, `stream.rs`; `Plain` and `Display` in `plain.rs` and
//! `display.rs`). One `Annotation` for every IR (`annotation.rs`).

mod annotation;
mod builder;
mod display;
mod plain;
mod pretty;
mod primitives;
mod render;
mod stream;

pub use annotation::{Annotation, Doc, Special};
pub use builder::{DocBuilder, WithAux, shortest};
pub use display::Display;
pub use plain::{PLAIN, Plain};
pub use pretty::Pretty;
pub(crate) use pretty::keyworded;
pub use render::Printer;
