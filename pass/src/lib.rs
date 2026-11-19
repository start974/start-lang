//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexing ─► parsing ─► lowering ─► resolution ─► inference ─► type_checking ─► codegen ─► execution
//!                 tokens      pir         sir           kir          kir             tir          lir         values
//! ```
//!
//! Each pass is a trait on its input, giving the next representation or
//! every error, so a tool chains them: `text.lex(source, kind)`, `tokens.parse()`,
//! `pir.lower()`, `sir.resolve(&env)`, `kir.infer(&env)`,
//! `kir.type_check(&env)`, `tir.generate()` (no error), `lir.execute(&mut vm)`
//! (no error). The resolution, inference and type checking envs and the vm
//! keep their state between modules (a file, an input of the TUI); each
//! tool (`startlang/src/run.rs`, the TUI, the LSP) chains the passes on a
//! text, and prints the representations `--debug` asks for. The formatter
//! alone chains `lexing`, `parsing` and `formatting` (`pir` → `pir`), then
//! prints `pir`. `Error` holds the errors of every pass, each one turned
//! into it by `From`: `Partial::and_then` turns those of the next pass.

mod chumsky_span;
pub mod codegen;
mod error;
pub mod execution;
pub mod formatting;
mod grammar;
pub mod inference;
pub mod lexing;
pub mod lowering;
mod markdown;
pub mod parsing;
pub mod resolution;
pub mod type_checking;

pub use error::Error;
