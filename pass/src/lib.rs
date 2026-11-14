//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexing ─► parsing ─► lowering ─► resolution ─► inference ─► type_checking ─► codegen ─► execution
//!                 tokens      pir         sir           kir          kir             tir          lir         values
//! ```
//!
//! Each pass is a trait on its input, giving the next representation or
//! every error, so a tool chains them: `text.lex(source)`, `tokens.parse()`,
//! `pir.lower()` (no error), `sir.resolve_shadowed(&scope)`, `kir.infer(&mut env)`,
//! `kir.type_check(&type_checker)`, `tir.generate(&mut codegen)`,
//! `lir.execute(&mut vm)`. The resolver scope, the inference environment, the type checker, the codegen and the vm
//! keep their state between modules (a file, an input of the TUI); each
//! tool (`startlang/src/run.rs`, the TUI, the LSP) chains the passes on a
//! text, and prints the representations `--debug` asks for.

pub mod codegen;
pub mod execution;
mod grammar;
pub mod inference;
pub mod lexing;
pub mod lowering;
pub mod parsing;
pub mod resolution;
pub mod type_checking;
