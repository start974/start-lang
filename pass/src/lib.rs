//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexer ─► parser ─► lowerer ──► resolver ──► typing ─► codegen ─► vm
//!             tokens    pir        sir          kir          tir        lir      values
//! ```
//!
//! Each pass implements `Pass`: its builder sets its parameters one by one,
//! `build` makes it, then `run` runs it
//! (`Codegen::builder().debug(true).build().run(&tir)`); the lexer, the parser, the lowerer, the resolver and the typer are traits on their input (`text.lex(source)`, `tokens.parse()`, `pir.lower()`, `sir.resolve::<Ordered>(program)`, `kir.typecheck(&mut typer)`), the vm is apart (`Vm::new()`). Its `run` takes the `Checked` IR of the pass before and returns, through
//! `check`, either the next representation, `Checked` (no error), or every
//! error. The typer, the codegen and the vm keep their state between modules
//! (a file, an input of the TUI), the resolver is given the program of the
//! previous ones and gives it back with the new module; each tool (`startlang/src/run.rs`,
//! the TUI, the LSP) builds its passes and runs them on a text.

mod checked;
pub mod codegen;
mod grammar;
pub mod lexer;
pub mod lowerer;
pub mod parser;
mod pass;
pub mod resolver;
pub mod typing;
pub mod vm;

pub use checked::{Checked, CheckedResult};
pub use pass::{Builder, Pass};
