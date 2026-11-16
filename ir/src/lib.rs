//! Intermediate representations of startlang, one module per stage:
//!
//! - `token`: tokens, with their comments (built by `lexing`);
//! - `pir`: parse IR, concrete syntax tree (built by `parsing`);
//! - `sir`: surface IR, untyped abstract syntax tree, no name resolved (built
//!   by `lowering`);
//! - `kir`: kernel IR, names resolved (built by `resolution`);
//! - `tir`: typed IR, typed abstract syntax tree (built by `type_checking`);
//! - `lir`: low IR, backend-independent code (built by `codegen`, run by `vm`).
//!
//! See `doc/design/pipeline.md`.

mod common;
pub mod kir;
pub mod lir;
pub use location;
pub mod pir;
pub mod sir;
pub mod tir;
pub mod token;
