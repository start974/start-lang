//! Intermediate representations of startlang, one module per stage:
//!
//! - `token`: tokens, with their comments (built by `lexing`);
//! - `pir`: parse IR, concrete syntax tree (built by `parsing`);
//! - `sir`: surface IR, untyped abstract syntax tree, no name resolved (built
//!   by `lowering`);
//! - `kir`: kernel IR, names resolved (built by `resolution`);
//! - `tir`: typed IR, typed abstract syntax tree (built by `type_checking`);
//! - `lir`: low IR, backend-independent code (built by `codegen`, run by `vm`);
//! - `value`: what the `vm` gives back, a value per `Eval`.
//!
//! Shared by every IR: `documentation` (the markdown of a `(** … *)`),
//! `builtin` (the types known by the compiler, and the numbers stored in their
//! smallest type) and `printer` (`Annotation`, the annotations of every IR, `Pretty`,
//! `Printer`).
//!
//! See `doc/design/pipeline.md`.

pub mod builtin;
pub mod documentation;
pub mod kir;
pub mod lir;
pub use location;
pub mod pir;
pub mod printer;
pub mod sir;
pub mod tir;
pub mod token;
pub mod value;
