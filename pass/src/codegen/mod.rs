//! `tir` → `lir`: the code to answer the `Eval`s of a module. Each defined
//! expression becomes a global, named by its id, in the order of the ids
//! (topological: the resolution); the entry: the `main` of a file of code (not
//! a global), else each `Eval` in command order. Types and spans are dropped.
//! No state: a global of a previous module (an input of the TUI) is named by
//! its id too. No error: `tir` has none.

mod expression;
mod global;
mod module;

use ir::{lir, tir};

// ============================================================================
// Generating
// ============================================================================

/// `tir` → `lir`: `tir.generate()`
pub trait Generating {
    /// the code of the typed module: its globals, then its `main`
    fn generate(&self) -> lir::Module;
}

impl Generating for tir::Module {
    fn generate(&self) -> lir::Module {
        module::generate(self)
    }
}
