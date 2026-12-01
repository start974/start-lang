//! Printing shared by every IR: a node builds a document annotated with what
//! each piece is (`Pretty`, in `pretty.rs`), a `Printer` lays it out and
//! writes each annotated piece with its look (`render.rs`, `stream.rs`). Each IR has its
//! own annotations.

mod builder;
mod pretty;
mod primitives;
mod render;
mod stream;

pub use builder::{DocBuilder, WithAux, shortest};
pub use pretty::Pretty;
pub use render::{Display, Plain, Printer};
