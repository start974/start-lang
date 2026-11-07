//! Every compilation pass, one module each; a tool calls them one after the
//! other on a whole file:
//!
//! ```text
//! source ─► lexer ─► parser ─► lowering ─► resolution ─► typing ─► codegen ─► vm
//!             tokens    pir        sir          kir          tir        lir      values
//! ```
//!
//! Each pass implements `Pass`: it is made with `new` from its settings, built
//! by their builder (`Lexer::new(lexer::Settings::builder().debug(true).build())`),
//! and keeps them; the vm is apart (`Vm::new()`). Its `run` takes the `Checked` IR of the pass before and returns, through
//! `Partial::check`, either the next representation, `Checked` (no error), or a
//! `Partial`: the representation as far as it could be built, and every
//! error. The resolver, the typer, the codegen and the vm keep their state
//! between modules (a file, an input of the TUI); each tool (`startlang/src/run.rs`,
//! the TUI, the LSP) builds its passes and runs them on a text.

pub mod codegen;
mod grammar;
pub mod lexer;
pub mod lowering;
pub mod parser;
mod partial;
mod pass;
pub mod resolution;
pub mod typing;
pub mod vm;

pub use partial::{Checked, CheckedResult, Partial};
pub use pass::{Pass, Settings, SettingsBuilder};
