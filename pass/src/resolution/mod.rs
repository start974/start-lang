//! `sir` → `kir`, for every file of a project (files, TUI inputs): each file
//! makes a module. First the dependency graph of the file on its `sir`
//! (`Graph`): a vertex per definition, the target of each use of a name, in
//! the scope of the kind of the file (`FileKind`); then its order, each
//! definition after the ones it uses; then the `kir` built from both, its
//! definitions declared in that order: the order of their ids.

mod building;
mod env;
mod error;
mod graph;
mod resolving;
pub use env::Env;
pub use error::Error;
pub use graph::{Def, Graph, Target, Vertex};

use diagnostic::Partial;

// ============================================================================
// Resolving
// ============================================================================

/// `sir` → `kir`: `file.resolve(&env)`, `literal.resolve(&env)`; `env` is
/// unchanged, keeping the module for the next files is up to the caller
/// (`Env::keep`)
pub trait Resolving {
    /// the node of `kir` resolved
    type Output;

    /// `self` resolved, in the scope of `env`, with every error found
    fn resolve(&self, env: &Env) -> Partial<Self::Output, Error>;
}
