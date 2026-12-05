//! Low IR: the code to answer the `Eval`s of a `tir`.
//!
//! Built from `tir` by `codegen`, run by the `vm` (Cranelift in
//! v0.2.0-beta.5): no command, no span, no type (erased: a value keeps its
//! shape only). A module is its definitions, a global each, in topological
//! order (each one after its uses), then its entry: the values to get back
//! at the end, one per `Eval` of a sandbox, or the `main` of a file of code.
//! A global is named by the id of its definition in `tir`; its name is only
//! kept as a symbol for debugging.

pub mod expr;
pub mod global;
pub mod module;
pub mod output;
pub mod printer;

pub use crate::kir::ExprId;
pub use crate::tir::Literal;
pub use expr::Expression;
pub use global::Global;
pub use module::{Entry, Module};
pub use output::Output;
