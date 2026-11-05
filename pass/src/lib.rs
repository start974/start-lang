//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexer ─► parser ─► lowering ─► resolution ─► typing ─► codegen ─► vm
//!             tokens    pir        sir          kir          tir        lir      values
//! ```
//!
//! Each pass is built with its builder when it takes arguments
//! (`Lexer::builder().offset(n).build()`), else with `new` (`Vm::new()`); its
//! `run` takes the `Checked` IR of the pass before and returns, through
//! `Partial::check`, either the next representation, `Checked` (no error), or a
//! `Partial`: the representation as far as it could be built, and every
//! error. The resolver, the typer, the codegen and the vm keep their state
//! between modules (a file, an input of the TUI); each tool (`startlang/src/run.rs`,
//! the TUI, the LSP) builds its passes and runs them on a text.

pub mod codegen;
pub mod lexer;
pub mod lowering;
pub mod parser;
mod partial;
pub mod resolution;
pub mod typing;
pub mod vm;

pub use partial::{Checked, CheckedResult, Partial};
