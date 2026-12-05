//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexing ─► parsing ─► lowering ─► resolution ─► inference ─► type_checking ─► codegen ─► execution
//!                 tokens      pir         sir           kir          kir             tir          lir         values
//! ```
//!
//! Each pass is a trait on its input, giving the next representation or
//! every error, so a tool chains them: `text.lex(source, kind)`,
//! `tokens.parse()`, `pir.lower()`, `sir.resolve(&env)`, `kir.infer(&env)`,
//! `kir.type_check(&env)`, `tir.generate()` (no error), `lir.execute(&mut vm)`
//! (no error). The resolution, inference and type checking envs and the vm
//! keep their state between modules (a file, an input of the TUI); each tool
//! (`startlang/src/run/mod.rs`, the TUI, the LSP) chains the passes on a text,
//! and prints the representations `--debug` asks for. The formatter alone
//! chains `lexing`, `parsing` and `formatting` (`pir` → `pir`), then prints
//! `pir`. Each pass has its error; a tool holds those of the passes it chains
//! in its own, each one turned into it by `From`: `Partial::and_then` turns
//! those of the next pass. `common` is no pass: the errors of reading a file
//! and of its extension, which every tool can give, and what several passes
//! share, private (`chumsky_span`, `grammar`).

pub mod codegen;
pub mod common;
pub mod execution;
pub mod formatting;
pub mod inference;
pub mod lexing;
pub mod lowering;
pub mod parsing;
pub mod resolution;
pub mod type_checking;
