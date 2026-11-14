//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexer ─► parser ─► lowerer ──► resolver ──► inference ──► typing ─► codegen ─► vm
//!             tokens    pir        sir          kir           kir           tir        lir      values
//! ```
//!
//! Each pass is a trait on its input, giving the next representation or
//! every error, so a tool chains them: `text.lex(source)`, `tokens.parse()`,
//! `pir.lower()` (no error), `sir.resolve_shadowed(&scope)`, `kir.infer(&mut env)`,
//! `kir.typecheck(&mut typer)`, `tir.generate(&mut codegen)`,
//! `lir.execute(&mut vm)`. The resolver scope, the inference environment, the typer, the codegen and the vm
//! keep their state between modules (a file, an input of the TUI); each
//! tool (`startlang/src/run.rs`, the TUI, the LSP) chains the passes on a
//! text, and prints the representations `--debug` asks for.

pub mod codegen;
mod grammar;
pub mod inference;
pub mod lexer;
pub mod lowerer;
pub mod parser;
pub mod resolver;
pub mod typing;
pub mod vm;
